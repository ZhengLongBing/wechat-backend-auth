# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-01-05

### Added
- Initial release of `wechat-backend-auth`
- Stateless WeChat OAuth client for backend API developers
- Core functionality:
  - `exchange_code`: Exchange authorization code for access token
  - `get_user_info`: Retrieve user information using access token
  - `validate_token`: Check if an access token is still valid
  - `refresh_token`: Refresh access token using refresh token
- Type-safe wrapper types:
  - `AppId`, `AppSecret` for application credentials
  - `AuthorizationCode`, `AccessToken`, `RefreshToken`, `OpenId` for OAuth tokens
  - All sensitive data wrapped in `SecretString` for security
- Configurable HTTP client with retry logic
- Comprehensive error handling with `WeChatError` type
- Support for WeChat Official Accounts, Open Platform, and Mobile Apps
- Full async/await support with Tokio runtime

### Documentation
- Comprehensive README with usage examples
- Examples for common scenarios:
  - RESTful API integration with Axum
  - Token storage with Redis
  - Token refresh workflows
  - Token validation
- API documentation with detailed code examples

[0.1.0]: https://github.com/zhenglongbing/wechat-backend-auth/releases/tag/v0.1.0
