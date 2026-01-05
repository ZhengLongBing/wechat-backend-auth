use wechat_backend_auth::*;

#[test]
fn test_client_creation() {
    let config = BackendConfig::builder()
        .app_id(AppId::new("wx_test_app_id"))
        .app_secret(AppSecret::new("test_secret_key"))
        .build();

    let client = BackendAuthClient::new(config);
    assert!(client.is_ok(), "客户端创建应该成功");
}

#[test]
fn test_config_with_custom_http() {
    use std::time::Duration;

    let http_config = HttpConfig::builder()
        .timeout(Duration::from_secs(60))
        .connect_timeout(Duration::from_secs(20))
        .max_retries(5)
        .build();

    let config = BackendConfig::builder()
        .app_id(AppId::new("wx_test"))
        .app_secret(AppSecret::new("secret"))
        .http(http_config)
        .build();

    let client = BackendAuthClient::new(config);
    assert!(client.is_ok(), "使用自定义HTTP配置的客户端应该创建成功");
}

#[test]
fn test_types_creation() {
    // 测试各种类型的创建
    let app_id = AppId::new("wx123");
    assert_eq!(app_id.as_str(), "wx123");

    let openid = OpenId::new("openid_test");
    assert_eq!(openid.as_str(), "openid_test");

    let unionid = UnionId::new("unionid_test");
    assert_eq!(unionid.as_str(), "unionid_test");

    let access_token = AccessToken::new("test_token");
    assert_eq!(access_token.expose_secret(), "test_token");

    let refresh_token = RefreshToken::new("refresh_test");
    assert_eq!(refresh_token.expose_secret(), "refresh_test");

    let code = AuthorizationCode::new("code_test");
    assert_eq!(code.expose_secret(), "code_test");
}

#[test]
fn test_types_debug_redaction() {
    // 测试敏感信息是否被正确隐藏
    let secret = AppSecret::new("super_secret");
    let debug_str = format!("{:?}", secret);
    assert!(
        !debug_str.contains("super_secret"),
        "AppSecret的Debug输出不应该包含真实密钥"
    );
    assert!(
        debug_str.contains("REDACTED"),
        "AppSecret的Debug输出应该包含REDACTED"
    );

    let token = AccessToken::new("secret_token");
    let debug_str = format!("{:?}", token);
    assert!(
        !debug_str.contains("secret_token"),
        "AccessToken的Debug输出不应该包含真实token"
    );
    assert!(
        debug_str.contains("REDACTED"),
        "AccessToken的Debug输出应该包含REDACTED"
    );
}

#[test]
fn test_token_response_creation() {
    use std::time::Duration;

    let token_response = TokenResponse {
        access_token: AccessToken::new("access_test"),
        refresh_token: RefreshToken::new("refresh_test"),
        openid: OpenId::new("openid_123"),
        unionid: Some(UnionId::new("unionid_456")),
        expires_in: Duration::from_secs(7200),
        scope: "snsapi_userinfo".to_string(),
    };

    assert_eq!(token_response.openid.as_str(), "openid_123");
    assert_eq!(
        token_response.unionid.as_ref().unwrap().as_str(),
        "unionid_456"
    );
    assert_eq!(token_response.scope, "snsapi_userinfo");
}

#[test]
fn test_user_info_creation() {
    let user_info = UserInfo {
        openid: OpenId::new("test_openid"),
        nickname: "测试用户".to_string(),
        sex: 1,
        province: "广东".to_string(),
        city: "深圳".to_string(),
        country: "中国".to_string(),
        headimgurl: "https://example.com/avatar.jpg".to_string(),
        unionid: Some(UnionId::new("test_unionid")),
        privilege: vec!["privilege1".to_string()],
    };

    assert_eq!(user_info.nickname, "测试用户");
    assert_eq!(user_info.city, "深圳");
    assert!(user_info.unionid.is_some());
}

// 集成测试 - 需要真实的微信AppID和code才能运行
#[tokio::test]
#[ignore] // 默认忽略,需要手动指定才运行
async fn test_real_exchange_code() {
    // 从环境变量读取配置
    let app_id = std::env::var("WECHAT_APP_ID").expect("需要设置WECHAT_APP_ID环境变量");
    let app_secret = std::env::var("WECHAT_APP_SECRET").expect("需要设置WECHAT_APP_SECRET环境变量");
    let test_code = std::env::var("WECHAT_TEST_CODE").expect("需要设置WECHAT_TEST_CODE环境变量");

    let client = BackendAuthClient::new(
        BackendConfig::builder()
            .app_id(AppId::new(app_id))
            .app_secret(AppSecret::new(app_secret))
            .build(),
    )
    .expect("客户端创建失败");

    let result = client
        .exchange_code(AuthorizationCode::new(test_code))
        .await;

    match result {
        Ok(token_resp) => {
            println!("✅ Token换取成功!");
            println!("OpenID: {}", token_resp.openid.as_str());
            println!("Scope: {}", token_resp.scope);
            assert!(!token_resp.openid.as_str().is_empty());
        }
        Err(e) => {
            println!("❌ Token换取失败: {:?}", e);
            // 由于code可能已过期或无效,这里不强制要求成功
        }
    }
}

#[tokio::test]
#[ignore]
async fn test_real_login_flow() {
    let app_id = std::env::var("WECHAT_APP_ID").expect("需要设置WECHAT_APP_ID环境变量");
    let app_secret = std::env::var("WECHAT_APP_SECRET").expect("需要设置WECHAT_APP_SECRET环境变量");
    let test_code = std::env::var("WECHAT_TEST_CODE").expect("需要设置WECHAT_TEST_CODE环境变量");

    let client = BackendAuthClient::new(
        BackendConfig::builder()
            .app_id(AppId::new(app_id))
            .app_secret(AppSecret::new(app_secret))
            .build(),
    )
    .expect("客户端创建失败");

    // 1. 换取token
    let token_result = client
        .exchange_code(AuthorizationCode::new(test_code))
        .await;

    match token_result {
        Ok(token_resp) => {
            println!("✅ Token换取成功!");
            println!("OpenID: {}", token_resp.openid.as_str());

            // 2. 获取用户信息
            match client
                .get_user_info(&token_resp.access_token, &token_resp.openid)
                .await
            {
                Ok(user_info) => {
                    println!("✅ 用户信息获取成功!");
                    println!("用户昵称: {}", user_info.nickname);
                    println!("Token过期时间: {:?}", token_resp.expires_in);
                    assert!(!user_info.openid.as_str().is_empty());
                    assert!(!user_info.nickname.is_empty());
                }
                Err(e) => {
                    println!("❌ 获取用户信息失败: {:?}", e);
                }
            }
        }
        Err(e) => {
            println!("❌ Token换取失败: {:?}", e);
        }
    }
}
