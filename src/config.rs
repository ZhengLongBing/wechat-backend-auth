use crate::types::{AppId, AppSecret};
use std::time::Duration;
use typed_builder::TypedBuilder;

/// HTTP传输层配置
#[derive(Debug, Clone, TypedBuilder)]
pub struct HttpConfig {
    /// 请求超时时间（默认30秒）
    #[builder(default = Duration::from_secs(30))]
    pub timeout: Duration,

    /// 连接超时时间（默认10秒）
    #[builder(default = Duration::from_secs(10))]
    pub connect_timeout: Duration,

    /// 最大重试次数（默认3次）
    #[builder(default = 3)]
    pub max_retries: u32,

    /// 重试延迟（默认1秒）
    #[builder(default = Duration::from_secs(1))]
    pub retry_delay: Duration,
}

impl Default for HttpConfig {
    fn default() -> Self {
        Self::builder().build()
    }
}

/// 后端授权配置
#[derive(Debug, Clone, TypedBuilder)]
pub struct BackendConfig {
    /// 微信应用ID（公众号、开放平台、移动应用通用）
    pub app_id: AppId,

    /// 应用密钥
    pub app_secret: AppSecret,

    /// HTTP传输层配置
    #[builder(default)]
    pub http: HttpConfig,
}

impl BackendConfig {
    /// 获取应用ID
    pub fn app_id(&self) -> &AppId {
        &self.app_id
    }

    /// 获取应用密钥
    pub fn app_secret(&self) -> &AppSecret {
        &self.app_secret
    }

    /// 获取HTTP配置
    pub fn http_config(&self) -> &HttpConfig {
        &self.http
    }
}
