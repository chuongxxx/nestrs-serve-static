use std::path::PathBuf;

use crate::interfaces::{RenderPath, ServeStaticModuleOptions};
use crate::loaders::abstract_loader::{
    AbstractLoader, AdapterKind, ApplicationConfig, RegisteredRoute, RegisteredStaticAssets,
    RegistrationPlan, StaticAssetsBackend,
};
use crate::serve_static_constants::{DEFAULT_EXPRESS_RENDER_PATH, DEFAULT_ROOT_PATH};
use crate::utils::{validateGlobalPrefix, validatePath};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExpressLoader;

impl AbstractLoader for ExpressLoader {
    fn register(
        &self,
        _httpAdapter: AdapterKind,
        config: &ApplicationConfig,
        optionsArr: &[ServeStaticModuleOptions],
    ) -> RegistrationPlan {
        let mut plan = RegistrationPlan::default();
        let globalPrefix = config.getGlobalPrefix();

        for original_options in optionsArr {
            let mut options = original_options.clone();
            options.renderPath = Some(
                options
                    .renderPath
                    .unwrap_or_else(|| RenderPath::Path(DEFAULT_EXPRESS_RENDER_PATH.to_owned())),
            );

            let clientPath = options
                .rootPath
                .clone()
                .unwrap_or_else(|| PathBuf::from(DEFAULT_ROOT_PATH));
            let indexFilePath = self.getIndexFilePath(&clientPath);

            if !globalPrefix.is_empty()
                && options.useGlobalPrefix
                && validateGlobalPrefix(globalPrefix)
            {
                options.serveRoot = Some(format!(
                    "/{}{}",
                    globalPrefix,
                    options.serveRoot.clone().unwrap_or_default()
                ));
            }

            plan.static_assets.push(RegisteredStaticAssets {
                backend: StaticAssetsBackend::ExpressActixFiles,
                root: clientPath,
                prefix: options.serveRoot.clone(),
                wildcard: true,
            });

            let render_path = if let Some(serveRoot) = &options.serveRoot {
                match options.renderPath.clone().expect("renderPath initialized") {
                    RenderPath::Path(path) => {
                        RenderPath::Path(format!("{serveRoot}{}", validatePath(&path)))
                    }
                    regexp => regexp,
                }
            } else {
                options.renderPath.clone().expect("renderPath initialized")
            };

            plan.routes.push(RegisteredRoute {
                method: "GET".to_owned(),
                path: render_path,
                index_file_path: indexFilePath,
                excluded_paths: options.exclude.clone(),
                fallthrough: options
                    .serveStaticOptions
                    .as_ref()
                    .and_then(|serve_options| serve_options.fallthrough)
                    .unwrap_or(true),
            });
        }

        plan
    }
}
