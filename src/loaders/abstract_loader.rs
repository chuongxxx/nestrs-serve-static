use std::path::{Path, PathBuf};

use crate::interfaces::{RenderPath, ServeStaticModuleOptions};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdapterKind {
    Express,
    Fastify,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplicationConfig {
    global_prefix: String,
}

impl ApplicationConfig {
    pub fn new(global_prefix: impl Into<String>) -> Self {
        Self {
            global_prefix: global_prefix.into(),
        }
    }

    pub fn getGlobalPrefix(&self) -> &str {
        &self.global_prefix
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StaticAssetsBackend {
    ExpressActixFiles,
    FastifyTowerHttp,
    Noop,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredStaticAssets {
    pub backend: StaticAssetsBackend,
    pub root: PathBuf,
    pub prefix: Option<String>,
    pub wildcard: bool,
}

impl RegisteredStaticAssets {
    pub fn actix_files(&self) -> actix_files::Files {
        let mount = self.prefix.as_deref().unwrap_or("/");
        actix_files::Files::new(mount, &self.root)
    }

    pub fn tower_serve_dir(&self) -> tower_http::services::ServeDir {
        tower_http::services::ServeDir::new(&self.root)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredRoute {
    pub method: String,
    pub path: RenderPath,
    pub index_file_path: PathBuf,
    pub excluded_paths: Vec<String>,
    pub fallthrough: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegistrationPlan {
    pub static_assets: Vec<RegisteredStaticAssets>,
    pub routes: Vec<RegisteredRoute>,
    pub errors: Vec<String>,
}

pub trait AbstractLoader {
    fn register(
        &self,
        httpAdapter: AdapterKind,
        config: &ApplicationConfig,
        options: &[ServeStaticModuleOptions],
    ) -> RegistrationPlan;

    fn getIndexFilePath(&self, clientPath: &Path) -> PathBuf {
        clientPath.join("index.html")
    }
}
