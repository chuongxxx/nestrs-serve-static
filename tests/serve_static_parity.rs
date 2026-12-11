use std::path::PathBuf;

use serve_static::loaders::AbstractLoader;
use serve_static::{
    AdapterKind, ApplicationConfig, DEFAULT_EXPRESS_RENDER_PATH, DEFAULT_FASTIFY_RENDER_PATH,
    DEFAULT_ROOT_PATH, ExpressLoader, FastifyLoader, LoaderProvider, RenderPath,
    SERVE_STATIC_MODULE_OPTIONS, ServeStaticModule, ServeStaticModuleAsyncOptions,
    ServeStaticModuleOptions, ServeStaticOptions, StaticAssetsBackend, isRouteExcluded,
    serveStaticProviders, validateGlobalPrefix, validatePath,
};

#[test]
fn should_export_constants() {
    assert_eq!(SERVE_STATIC_MODULE_OPTIONS, "SERVE_STATIC_MODULE_OPTIONS");
    assert_eq!(DEFAULT_ROOT_PATH, "client");
    assert_eq!(DEFAULT_EXPRESS_RENDER_PATH, "{*any}");
    assert_eq!(DEFAULT_FASTIFY_RENDER_PATH, "*");
}

#[test]
fn should_validate_path_like_upstream() {
    assert_eq!(validatePath("api"), "/api");
    assert_eq!(validatePath("/api"), "/api");
    assert_eq!(validatePath(""), "");
}

#[test]
fn should_validate_global_prefix_like_upstream() {
    assert!(validateGlobalPrefix("api"));
    assert!(validateGlobalPrefix("/api"));
    assert!(!validateGlobalPrefix(""));
    assert!(!validateGlobalPrefix("/"));
}

#[test]
fn should_match_excluded_routes_without_query_string() {
    let paths = vec!["/api/*".to_owned(), "/admin/:id".to_owned()];
    assert!(isRouteExcluded("/api/users?active=true", &paths));
    assert!(isRouteExcluded("/admin/42", &paths));
    assert!(!isRouteExcluded("/public", &paths));
}

#[test]
fn for_root_should_register_options_provider() {
    let dynamic = ServeStaticModule::forRoot(vec![ServeStaticModuleOptions::default()]);
    assert_eq!(dynamic.module, "ServeStaticModule");
    assert_eq!(dynamic.providers.len(), 1);
    assert_eq!(dynamic.providers[0].provide, SERVE_STATIC_MODULE_OPTIONS);
}

#[test]
fn for_root_async_should_export_options_token() {
    let dynamic = ServeStaticModule::forRootAsync(ServeStaticModuleAsyncOptions {
        imports: vec!["ConfigModule".to_owned()],
        useClass: Some("StaticOptionsFactory".to_owned()),
        extraProviders: vec!["ExtraProvider".to_owned()],
        ..ServeStaticModuleAsyncOptions::default()
    });
    assert_eq!(dynamic.imports, vec!["ConfigModule"]);
    assert_eq!(dynamic.exports, vec![SERVE_STATIC_MODULE_OPTIONS]);
    assert_eq!(dynamic.providers.len(), 3);
}

#[test]
fn providers_should_select_loader_by_adapter() {
    assert!(matches!(
        serveStaticProviders(None),
        LoaderProvider::Noop(_)
    ));
    assert!(matches!(
        serveStaticProviders(Some(AdapterKind::Fastify)),
        LoaderProvider::Fastify(_)
    ));
    assert!(matches!(
        serveStaticProviders(Some(AdapterKind::Express)),
        LoaderProvider::Express(_)
    ));
}

#[test]
fn express_loader_should_apply_defaults_and_global_prefix() {
    let loader = ExpressLoader;
    let plan = loader.register(
        AdapterKind::Express,
        &ApplicationConfig::new("api"),
        &[ServeStaticModuleOptions {
            useGlobalPrefix: true,
            serveRoot: Some("/static".to_owned()),
            ..ServeStaticModuleOptions::default()
        }],
    );

    assert_eq!(
        plan.static_assets[0].backend,
        StaticAssetsBackend::ExpressActixFiles
    );
    assert_eq!(plan.static_assets[0].root, PathBuf::from(DEFAULT_ROOT_PATH));
    assert_eq!(plan.static_assets[0].prefix.as_deref(), Some("/api/static"));
    assert_eq!(
        plan.routes[0].path,
        RenderPath::Path(format!("/api/static/{DEFAULT_EXPRESS_RENDER_PATH}"))
    );
}

#[test]
fn fastify_loader_should_set_wildcard_false_and_fallthrough() {
    let loader = FastifyLoader;
    let plan = loader.register(
        AdapterKind::Fastify,
        &ApplicationConfig::new(""),
        &[ServeStaticModuleOptions {
            rootPath: Some(PathBuf::from("public")),
            serveStaticOptions: Some(ServeStaticOptions {
                fallthrough: Some(false),
                ..ServeStaticOptions::default()
            }),
            ..ServeStaticModuleOptions::default()
        }],
    );

    assert_eq!(
        plan.static_assets[0].backend,
        StaticAssetsBackend::FastifyTowerHttp
    );
    assert_eq!(plan.static_assets[0].root, PathBuf::from("public"));
    assert!(!plan.static_assets[0].wildcard);
    assert_eq!(
        plan.routes[0].path,
        RenderPath::Path(DEFAULT_FASTIFY_RENDER_PATH.to_owned())
    );
    assert!(!plan.routes[0].fallthrough);
}
