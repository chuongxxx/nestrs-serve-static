use nest_core::{
    HttpServerOptions, NestFactory, NestFactoryOptions,
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{
        AsyncModuleOptions, ModuleDefinition, ModuleMetadata, NativeProvider,
    },
};
use serve_static::{NativeServeStatic, NativeServeStaticModule, NativeServeStaticOptions};
use std::{net::SocketAddr, path::PathBuf, sync::Arc, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    time::timeout,
};

#[derive(Default)]
struct ConfigModule;
struct TestConfig {
    root: PathBuf,
    prefix: String,
}
#[derive(Default)]
struct Root;

fn fixture(root: PathBuf, prefix: &str) -> ModuleDefinition {
    let token = InjectionToken::of::<TestConfig>();
    let mut config = ModuleMetadata::new::<ConfigModule>("ConfigModule");
    config.providers.push(NativeProvider::value(
        token.clone(),
        "TestConfig",
        Arc::new(TestConfig {
            root,
            prefix: prefix.into(),
        }),
    ));
    config.exports.push(token.clone());
    let mut metadata = ModuleMetadata::new::<Root>("Root");
    metadata
        .imports
        .push(NativeServeStaticModule::forRootAsync(AsyncModuleOptions {
            imports: vec![ModuleDefinition::dynamic_module(config)],
            inject: vec![nest_core::common::OptionalFactoryDependency::required(
                token,
            )],
            providers: vec![],
            provideInjectionTokensFrom: vec![],
            useFactory: Arc::new(|args| {
                Box::pin(async move {
                    tokio::task::yield_now().await;
                    let cfg = args
                        .into_iter()
                        .next()
                        .flatten()
                        .ok_or("missing config")?
                        .downcast::<TestConfig>()
                        .map_err(|_| "bad config")?;
                    Ok(NativeServeStaticOptions {
                        rootPath: cfg.root.clone(),
                        serveRoot: cfg.prefix.clone(),
                    })
                })
            }),
        }));
    ModuleDefinition::dynamic_module(metadata)
}

async fn request(addr: SocketAddr, method: &str, path: &str) -> (u16, String, String) {
    timeout(Duration::from_secs(5), async {
        let mut socket = TcpStream::connect(addr).await.unwrap();
        socket
            .write_all(
                format!("{method} {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
                    .as_bytes(),
            )
            .await
            .unwrap();
        let mut data = String::new();
        socket.read_to_string(&mut data).await.unwrap();
        let (headers, body) = data.split_once("\r\n\r\n").unwrap();
        (
            headers
                .split_ascii_whitespace()
                .nth(1)
                .unwrap()
                .parse()
                .unwrap(),
            headers.to_lowercase(),
            body.to_owned(),
        )
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn native_config_dependency_installs_http_mount() {
    let fixture_dir = tempfile::tempdir().unwrap();
    let public = fixture_dir.path().join("public");
    std::fs::create_dir(&public).unwrap();
    std::fs::write(public.join("hello.txt"), "fixture public text").unwrap();
    std::fs::write(public.join(".fixture-hidden"), "fixture hidden marker").unwrap();
    std::fs::write(
        fixture_dir.path().join("outside.txt"),
        "fixture outside marker",
    )
    .unwrap();

    let app = NestFactory::createHttp(
        fixture(public, "/uploads/public"),
        NestFactoryOptions::embedded(),
    )
    .await
    .unwrap();
    let mount = app
        .get(&InjectionToken::of::<NativeServeStatic>(), None)
        .unwrap()
        .one()
        .unwrap()
        .downcast::<NativeServeStatic>()
        .unwrap();
    mount.install(&app).unwrap();
    let address = app
        .listenWithOptions(0, "127.0.0.1", HttpServerOptions::default())
        .await
        .unwrap();

    let (status, headers, body) = request(address, "GET", "/uploads/public/hello.txt").await;
    assert_eq!(status, 200);
    assert!(headers.contains("content-type: text/plain"));
    assert_eq!(body, "fixture public text");
    let (status, headers, body) = request(address, "HEAD", "/uploads/public/hello.txt").await;
    assert_eq!(status, 200);
    assert!(headers.contains("content-length: 19"));
    assert!(body.is_empty());
    for path in [
        "/uploads/public/missing",
        "/uploads/public",
        "/hello.txt",
        "/uploads/publicity/hello.txt",
        "/uploads/outside.txt",
        "/uploads/public/.fixture-hidden",
    ] {
        let (status, _, body) = request(address, "GET", path).await;
        assert_eq!(
            status,
            if path.ends_with("/.fixture-hidden") {
                403
            } else {
                404
            },
            "{path}"
        );
        assert!(
            !body.contains("fixture hidden marker") && !body.contains("fixture outside marker")
        );
    }
    app.close().await.unwrap();
}

#[tokio::test]
async fn unsafe_mount_config_fails_before_app_can_listen() {
    let root = tempfile::tempdir().unwrap();
    for (path, prefix) in [
        (root.path().to_path_buf(), "/"),
        (PathBuf::from("."), "/assets"),
        (root.path().join("missing"), "/assets"),
    ] {
        let result =
            NestFactory::createHttp(fixture(path, prefix), NestFactoryOptions::embedded()).await;
        assert!(result.is_err());
    }
}
