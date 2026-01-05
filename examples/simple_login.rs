use wechat_backend_auth::*;

/// 最简单的登录示例
///
/// 运行方法:
/// ```bash
/// export WECHAT_APP_ID="your_app_id"
/// export WECHAT_APP_SECRET="your_app_secret"
/// cargo run --example simple_login -- "code_from_frontend"
/// ```
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 从环境变量读取配置
    let app_id = std::env::var("WECHAT_APP_ID").expect("请设置WECHAT_APP_ID环境变量");
    let app_secret = std::env::var("WECHAT_APP_SECRET").expect("请设置WECHAT_APP_SECRET环境变量");

    // 从命令行参数获取code
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("用法: {} <code>", args[0]);
        eprintln!("示例: {} 051xABCD1234", args[0]);
        std::process::exit(1);
    }
    let code = &args[1];

    println!("🚀 初始化微信授权客户端...");

    // 创建客户端
    let client = BackendAuthClient::new(
        BackendConfig::builder()
            .app_id(AppId::new(app_id))
            .app_secret(AppSecret::new(app_secret))
            .build(),
    )?;

    println!("🔐 正在验证授权码: {}", code);

    // 步骤1: 换取token
    let token_result = client
        .exchange_code(AuthorizationCode::new(code.clone()))
        .await;

    match token_result {
        Ok(token_resp) => {
            // 步骤2: 获取用户信息
            match client
                .get_user_info(&token_resp.access_token, &token_resp.openid)
                .await
            {
                Ok(user_info) => {
                    println!("\n✅ 登录成功!\n");

                    println!("👤 用户信息:");
                    println!("   - OpenID: {}", user_info.openid.as_str());
                    println!("   - 昵称: {}", user_info.nickname);
                    println!(
                        "   - 性别: {}",
                        match user_info.sex {
                            1 => "男",
                            2 => "女",
                            _ => "未知",
                        }
                    );
                    println!(
                        "   - 地区: {}, {}, {}",
                        user_info.country, user_info.province, user_info.city
                    );
                    println!("   - 头像: {}", user_info.headimgurl);

                    if let Some(unionid) = &user_info.unionid {
                        println!("   - UnionID: {}", unionid.as_str());
                    }

                    println!("\n🎫 Token信息:");
                    println!("   - 有效期: {:?}", token_resp.expires_in);
                    println!("   - 作用域: {}", token_resp.scope);

                    println!("\n💡 提示:");
                    println!("   - 你可以将token存储到Redis或数据库");
                    println!("   - 你可以创建自己的JWT会话");
                    println!("   - Token会在{}秒后过期", token_resp.expires_in.as_secs());
                }
                Err(e) => {
                    eprintln!("\n❌ 获取用户信息失败: {}", e);
                }
            }
        }
        Err(WeChatError::InvalidCode) => {
            eprintln!("\n❌ 授权码无效 ");
            eprintln!("\n可能的原因:");
            eprintln!("   - 授权码已过期(5分钟有效期)");
            eprintln!("   - 授权码格式错误");
            eprintln!("   - AppID或AppSecret配置错误");
        }
        Err(WeChatError::CodeUsed) => {
            eprintln!("\n❌ 授权码已被使用");
            eprintln!("\n提示: 每个授权码只能使用一次,请重新获取");
        }
        Err(WeChatError::Transport(e)) => {
            eprintln!("\n❌ 网络错误: {}", e);
            eprintln!("\n提示: 请检查网络连接");
        }
        Err(e) => {
            eprintln!("\n❌ 错误: {}", e);
        }
    }

    Ok(())
}
