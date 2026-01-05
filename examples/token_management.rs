use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use wechat_backend_auth::*;

/// Token管理示例 - 使用内存缓存(生产环境应使用Redis)
///
/// 运行方法:
/// ```bash
/// export WECHAT_APP_ID="your_app_id"
/// export WECHAT_APP_SECRET="your_app_secret"
/// cargo run --example token_management
/// ```

// 简单的内存Token存储(生产环境应使用Redis)
struct TokenStore {
    tokens: Arc<RwLock<HashMap<String, (AccessToken, RefreshToken)>>>,
}

impl TokenStore {
    fn new() -> Self {
        Self {
            tokens: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    async fn save(&self, openid: &OpenId, access_token: AccessToken, refresh_token: RefreshToken) {
        let mut tokens = self.tokens.write().await;
        tokens.insert(openid.as_str().to_string(), (access_token, refresh_token));
        println!("💾 已保存token: {}", openid.as_str());
    }

    async fn get(&self, openid: &OpenId) -> Option<(AccessToken, RefreshToken)> {
        let tokens = self.tokens.read().await;
        tokens.get(openid.as_str()).cloned()
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🚀 Token管理示例\n");

    // 初始化
    let app_id = std::env::var("WECHAT_APP_ID").expect("请设置WECHAT_APP_ID环境变量");
    let app_secret = std::env::var("WECHAT_APP_SECRET").expect("请设置WECHAT_APP_SECRET环境变量");

    let client = BackendAuthClient::new(
        BackendConfig::builder()
            .app_id(AppId::new(app_id))
            .app_secret(AppSecret::new(app_secret))
            .build(),
    )?;

    let token_store = TokenStore::new();

    // 模拟场景1: 用户登录,换取token
    println!("📝 场景1: 用户登录 - 换取token");
    let demo_code = "demo_code_from_frontend"; // 实际使用时从前端获取

    match client
        .exchange_code(AuthorizationCode::new(demo_code))
        .await
    {
        Ok(token_resp) => {
            println!("✅ Token换取成功");

            // 存储token
            token_store
                .save(
                    &token_resp.openid,
                    token_resp.access_token.clone(),
                    token_resp.refresh_token.clone(),
                )
                .await;

            // 模拟场景2: 使用存储的token获取用户信息
            println!("\n📝 场景2: 使用缓存的token获取用户信息");

            if let Some((access_token, _)) = token_store.get(&token_resp.openid).await {
                match client
                    .get_user_info(&access_token, &token_resp.openid)
                    .await
                {
                    Ok(user_info) => {
                        println!("✅ 获取用户信息成功");
                        println!("   昵称: {}", user_info.nickname);
                    }
                    Err(WeChatError::AccessTokenExpired { .. }) => {
                        println!("⚠️  Token已过期,需要刷新");

                        // 模拟场景3: Token过期,自动刷新
                        println!("\n📝 场景3: 自动刷新过期的token");

                        if let Some((_, refresh_token)) = token_store.get(&token_resp.openid).await
                        {
                            match client.refresh_token(&refresh_token).await {
                                Ok(new_token) => {
                                    println!("✅ Token刷新成功");

                                    // 更新存储
                                    token_store
                                        .save(
                                            &new_token.openid,
                                            new_token.access_token,
                                            new_token.refresh_token,
                                        )
                                        .await;
                                }
                                Err(e) => {
                                    println!("❌ Token刷新失败: {}", e);
                                    println!("   需要用户重新授权");
                                }
                            }
                        }
                    }
                    Err(e) => {
                        println!("❌ 获取用户信息失败: {}", e);
                    }
                }
            }

            // 模拟场景4: 验证token有效性
            println!("\n📝 场景4: 验证token是否有效");

            if let Some((access_token, _)) = token_store.get(&token_resp.openid).await {
                match client
                    .validate_token(&access_token, &token_resp.openid)
                    .await
                {
                    Ok(true) => println!("✅ Token仍然有效"),
                    Ok(false) => println!("⚠️  Token已失效"),
                    Err(e) => println!("❌ 验证失败: {}", e),
                }
            }
        }
        Err(e) => {
            println!("❌ 这是一个演示示例,使用了假的code");
            println!("   实际错误: {}", e);
            println!("\n💡 在真实场景中:");
            println!("   1. 前端通过微信授权获取真实的code");
            println!("   2. 前端将code传给后端API");
            println!("   3. 后端使用此库验证code并获取用户信息");
            println!("   4. 后端将token存储到Redis或数据库");
            println!("   5. 后端创建自己的会话(如JWT)返回给前端");
        }
    }

    println!("\n📚 Token管理最佳实践:");
    println!("   ✅ access_token存Redis(2小时TTL)");
    println!("   ✅ refresh_token存数据库(30天有效期)");
    println!("   ✅ 定时任务在token快过期时自动刷新");
    println!("   ✅ 调用失败时尝试刷新token");
    println!("   ✅ refresh_token也过期时引导用户重新授权");

    Ok(())
}
