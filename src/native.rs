use nest_core::{
    Injectable, NestApplication,
    adapters::{StaticAssetsMount, StaticAssetsOptions},
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{
        AsyncModuleOptions, ModuleDefinition, ModuleMetadata, NativeInjectable,
    },
};
use std::{path::PathBuf, sync::Arc};

/// A dedicated public directory mounted at an explicit non-root URL prefix.
pub struct NativeServeStaticOptions {
    pub rootPath: PathBuf,
    pub serveRoot: String,
}

/// A validated mount resolved through Nest Core DI.
pub struct NativeServeStatic {
    mount: StaticAssetsMount,
}

impl NativeServeStatic {
    /// Register after app creation, before init/listen. Call once.
    pub fn install(&self, app: &NestApplication) -> Result<(), String> {
        app.useStaticAssetsWithOptions(self.mount.clone())
            .map(|_| ())
    }
}

#[Injectable]
impl NativeServeStatic {
    fn new(mount: Arc<StaticAssetsMount>) -> Self {
        Self {
            mount: (*mount).clone(),
        }
    }
}

fn validate(options: NativeServeStaticOptions) -> Result<StaticAssetsMount, String> {
    let prefix = options
        .serveRoot
        .strip_prefix('/')
        .ok_or("serveRoot must start with /")?;
    if prefix.split('/').any(|segment| {
        segment.is_empty()
            || segment.starts_with('.')
            || !segment
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
    }) {
        return Err("serveRoot must be a non-root literal URL path".into());
    }
    if !options.rootPath.is_absolute() {
        return Err("rootPath must be an absolute dedicated public directory".into());
    }
    let root = options
        .rootPath
        .canonicalize()
        .map_err(|_| "rootPath must exist")?;
    let cwd = std::env::current_dir()
        .and_then(|path| path.canonicalize())
        .map_err(|_| "cannot resolve application working directory")?;
    if !root.is_dir() || cwd.starts_with(&root) {
        return Err("rootPath must be a dedicated public directory, not the application directory or its ancestor".into());
    }
    Ok(StaticAssetsMount {
        root,
        options: StaticAssetsOptions {
            mountPath: options.serveRoot,
            indexFile: None,
            allowDotfiles: false,
            ..Default::default()
        },
    })
}

#[derive(Default)]
pub struct NativeServeStaticModule;

impl NativeServeStaticModule {
    pub fn for_root_async(
        options: AsyncModuleOptions<NativeServeStaticOptions>,
    ) -> ModuleDefinition {
        let factory = options.useFactory;
        let validated = AsyncModuleOptions {
            imports: options.imports,
            inject: options.inject,
            provideInjectionTokensFrom: options.provideInjectionTokensFrom,
            providers: options.providers,
            useFactory: Arc::new(move |args| {
                let pending = factory(args);
                Box::pin(async move { validate(pending.await?) })
            }),
        };
        let mut module = ModuleMetadata::new::<Self>("NativeServeStaticModule");
        module.providers.push(NativeServeStatic::provider());
        module
            .exports
            .push(InjectionToken::of::<NativeServeStatic>());
        module.registerAsync(InjectionToken::of::<StaticAssetsMount>(), validated)
    }

    pub fn forRootAsync(options: AsyncModuleOptions<NativeServeStaticOptions>) -> ModuleDefinition {
        Self::for_root_async(options)
    }
}
