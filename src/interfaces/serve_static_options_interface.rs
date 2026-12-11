use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone)]
pub struct ServeStaticModuleOptions {
    pub rootPath: Option<PathBuf>,
    pub renderPath: Option<RenderPath>,
    pub useGlobalPrefix: bool,
    pub serveRoot: Option<String>,
    pub exclude: Vec<String>,
    pub serveStaticOptions: Option<ServeStaticOptions>,
}

impl Default for ServeStaticModuleOptions {
    fn default() -> Self {
        Self {
            rootPath: None,
            renderPath: None,
            useGlobalPrefix: false,
            serveRoot: None,
            exclude: Vec::new(),
            serveStaticOptions: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderPath {
    Path(String),
    RegExp(String),
}

impl From<&str> for RenderPath {
    fn from(value: &str) -> Self {
        Self::Path(value.to_owned())
    }
}

#[derive(Clone)]
pub struct ServeStaticOptions {
    pub acceptRanges: Option<bool>,
    pub cacheControl: Option<bool>,
    pub dotfiles: Option<String>,
    pub etag: Option<bool>,
    pub fallthrough: Option<bool>,
    pub extensions: Vec<String>,
    pub immutable: Option<bool>,
    pub index: StaticIndexOption,
    pub lastModified: Option<bool>,
    pub maxAge: Option<MaxAge>,
    pub redirect: Option<bool>,
    pub setHeaders: Option<SetHeaders>,
    pub preCompressed: Option<bool>,
    pub decorateReply: Option<bool>,
}

impl Default for ServeStaticOptions {
    fn default() -> Self {
        Self {
            acceptRanges: None,
            cacheControl: None,
            dotfiles: None,
            etag: None,
            fallthrough: None,
            extensions: Vec::new(),
            immutable: None,
            index: StaticIndexOption::Default,
            lastModified: None,
            maxAge: None,
            redirect: None,
            setHeaders: None,
            preCompressed: None,
            decorateReply: None,
        }
    }
}

pub type SetHeaders = Arc<dyn Fn(&mut HeaderSink, &str, &StaticFileStat) + Send + Sync>;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HeaderSink {
    pub headers: Vec<(String, String)>,
}

impl HeaderSink {
    pub fn set_header(&mut self, name: impl Into<String>, value: impl Into<String>) {
        self.headers.push((name.into(), value.into()));
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaticFileStat {
    pub len: u64,
    pub is_file: bool,
    pub is_dir: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MaxAge {
    Millis(u64),
    Text(String),
    Duration(Duration),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StaticIndexOption {
    Default,
    Disabled,
    File(String),
    Files(Vec<String>),
}

impl Default for StaticIndexOption {
    fn default() -> Self {
        Self::Default
    }
}

pub trait ServeStaticModuleOptionsFactory: Send + Sync {
    fn createLoggerOptions(&self) -> Vec<ServeStaticModuleOptions>;

    fn create_logger_options(&self) -> Vec<ServeStaticModuleOptions> {
        self.createLoggerOptions()
    }
}

#[derive(Clone, Default)]
pub struct ServeStaticModuleAsyncOptions {
    pub imports: Vec<String>,
    pub isGlobal: bool,
    pub useExisting: Option<String>,
    pub useClass: Option<String>,
    pub useFactory: Option<Arc<dyn Fn() -> Vec<ServeStaticModuleOptions> + Send + Sync>>,
    pub inject: Vec<String>,
    pub extraProviders: Vec<String>,
}
