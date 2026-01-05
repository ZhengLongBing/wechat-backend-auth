use crate::config::HttpConfig;
use crate::error::{TransportError, WeChatError, from_errcode};
use crate::types::RawResponse;
use reqwest::Client;
use serde::de::DeserializeOwned;
use std::time::Duration;
use tokio::time::sleep;

/// HTTP传输层
pub struct HttpTransport {
    client: Client,
    max_retries: u32,
    retry_delay: Duration,
}

impl HttpTransport {
    /// 创建新的HTTP传输实例
    pub fn new(config: &HttpConfig) -> Result<Self, WeChatError> {
        let client = Client::builder()
            .timeout(config.timeout)
            .connect_timeout(config.connect_timeout)
            .build()
            .map_err(|e| WeChatError::Configuration(format!("HTTP客户端创建失败: {}", e)))?;

        Ok(Self {
            client,
            max_retries: config.max_retries,
            retry_delay: config.retry_delay,
        })
    }

    /// 发送GET请求并解析响应
    pub async fn get<T>(&self, url: &str) -> Result<T, WeChatError>
    where
        T: DeserializeOwned,
    {
        let mut last_error = None;

        for attempt in 0..=self.max_retries {
            if attempt > 0 {
                sleep(self.retry_delay).await;
            }

            match self.execute_get(url).await {
                Ok(response) => return Ok(response),
                Err(e) => {
                    // 如果是API错误（非网络错误），直接返回，不重试
                    if matches!(
                        &e,
                        WeChatError::ApiError { .. }
                            | WeChatError::AccessTokenExpired { .. }
                            | WeChatError::InvalidCode
                            | WeChatError::CodeUsed
                            | WeChatError::RefreshTokenInvalid
                    ) {
                        return Err(e);
                    }
                    last_error = Some(e);
                }
            }
        }

        Err(last_error.unwrap_or_else(|| {
            WeChatError::Transport(TransportError::Other("所有重试均失败".to_string()))
        }))
    }

    /// 执行单次GET请求
    async fn execute_get<T>(&self, url: &str) -> Result<T, WeChatError>
    where
        T: DeserializeOwned,
    {
        let response = self.client.get(url).send().await?;

        let status = response.status();
        let response_text = response.text().await?;

        // 如果HTTP状态码不是2xx，返回错误
        if !status.is_success() {
            let preview = if response_text.len() > 200 {
                format!("{}...", &response_text[..200])
            } else {
                response_text.clone()
            };

            return Err(WeChatError::ResponseParseFailed {
                url: url.to_string(),
                error: format!("HTTP错误: {}", status),
                preview,
            });
        }

        // 尝试解析为RawResponse以检查微信API错误
        if let Ok(raw) = serde_json::from_str::<RawResponse<T>>(&response_text) {
            // 检查是否有错误码
            if let Some(errcode) = raw.errcode
                && errcode != 0
            {
                let errmsg = raw.errmsg.unwrap_or_else(|| "未知错误".to_string());
                return Err(from_errcode(errcode, errmsg));
            }

            // 如果有data字段，返回data
            if let Some(data) = raw.data {
                return Ok(data);
            }
        }

        // 尝试直接解析为目标类型
        serde_json::from_str(&response_text).map_err(|e| {
            let preview = if response_text.len() > 200 {
                format!("{}...", &response_text[..200])
            } else {
                response_text.clone()
            };

            WeChatError::ResponseParseFailed {
                url: url.to_string(),
                error: e.to_string(),
                preview,
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transport_creation() {
        let config = HttpConfig::default();
        let transport = HttpTransport::new(&config);
        assert!(transport.is_ok());
    }
}
