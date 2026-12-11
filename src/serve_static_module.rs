use crate::interfaces::{ServeStaticModuleAsyncOptions, ServeStaticModuleOptions};
use crate::loaders::{AbstractLoader, AdapterKind, ApplicationConfig, RegistrationPlan};
use crate::serve_static_constants::SERVE_STATIC_MODULE_OPTIONS;

#[derive(Clone)]
pub struct DynamicModule {
    pub module: &'static str,
    pub imports: Vec<String>,
    pub providers: Vec<Provider>,
    pub exports: Vec<String>,
}

#[derive(Clone)]
pub struct Provider {
    pub provide: String,
    pub kind: ProviderKind,
}

#[derive(Clone)]
pub enum ProviderKind {
    UseValue(Vec<ServeStaticModuleOptions>),
    UseFactory { inject: Vec<String> },
    UseClass(String),
    Extra(String),
}

#[derive(Clone)]
pub struct ServeStaticModule {
    pub moduleOptions: Vec<ServeStaticModuleOptions>,
}

impl ServeStaticModule {
    pub fn forRoot(options: Vec<ServeStaticModuleOptions>) -> DynamicModule {
        DynamicModule {
            module: "ServeStaticModule",
            imports: Vec::new(),
            providers: vec![Provider {
                provide: SERVE_STATIC_MODULE_OPTIONS.to_owned(),
                kind: ProviderKind::UseValue(options),
            }],
            exports: Vec::new(),
        }
    }

    pub fn for_root(options: Vec<ServeStaticModuleOptions>) -> DynamicModule {
        Self::forRoot(options)
    }

    pub fn forRootAsync(options: ServeStaticModuleAsyncOptions) -> DynamicModule {
        let mut providers = Self::createAsyncProviders(&options);
        providers.extend(
            options
                .extraProviders
                .iter()
                .cloned()
                .map(|provide| Provider {
                    provide: provide.clone(),
                    kind: ProviderKind::Extra(provide),
                }),
        );

        DynamicModule {
            module: "ServeStaticModule",
            imports: options.imports,
            providers,
            exports: vec![SERVE_STATIC_MODULE_OPTIONS.to_owned()],
        }
    }

    pub fn for_root_async(options: ServeStaticModuleAsyncOptions) -> DynamicModule {
        Self::forRootAsync(options)
    }

    fn createAsyncProviders(options: &ServeStaticModuleAsyncOptions) -> Vec<Provider> {
        if options.useExisting.is_some() || options.useFactory.is_some() {
            return vec![Self::createAsyncOptionsProvider(options)];
        }

        let mut providers = vec![Self::createAsyncOptionsProvider(options)];
        if let Some(useClass) = &options.useClass {
            providers.push(Provider {
                provide: useClass.clone(),
                kind: ProviderKind::UseClass(useClass.clone()),
            });
        }
        providers
    }

    fn createAsyncOptionsProvider(options: &ServeStaticModuleAsyncOptions) -> Provider {
        if options.useFactory.is_some() {
            return Provider {
                provide: SERVE_STATIC_MODULE_OPTIONS.to_owned(),
                kind: ProviderKind::UseFactory {
                    inject: options.inject.clone(),
                },
            };
        }

        Provider {
            provide: SERVE_STATIC_MODULE_OPTIONS.to_owned(),
            kind: ProviderKind::UseFactory {
                inject: vec![
                    options
                        .useExisting
                        .clone()
                        .or_else(|| options.useClass.clone())
                        .unwrap_or_default(),
                ],
            },
        }
    }

    pub fn onModuleInit<L: AbstractLoader>(
        &self,
        loader: &L,
        httpAdapter: AdapterKind,
        config: &ApplicationConfig,
    ) -> RegistrationPlan {
        loader.register(httpAdapter, config, &self.moduleOptions)
    }
}
