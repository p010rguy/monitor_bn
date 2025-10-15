# moniter_bn

## Languages
- [English](#english)
- [中文](#中文)

## English

Simple Rust monitor for Binance BTC/ETH perpetual contract prices, with optional Telegram notifications.

### Features
- Polls Binance futures ticker endpoint for `BTCUSDT` and `ETHUSDT`.
- Prints timestamped prices to the terminal every five seconds.
- Optionally broadcasts each polling batch to one or more Telegram chats (private or group).
- Resilient: keeps running even if Telegram configuration is missing or individual sends fail.

### Requirements
- Rust toolchain (Rust 1.75+ recommended).
- Network access to `https://fapi.binance.com` and (optionally) `https://api.telegram.org`.
- If using Telegram delivery, a bot token and target chat IDs.

### Getting Started
```bash
git clone <your-repo-url>
cd moniter_bn
cargo run
```
By default, the app prints prices to stdout only.

#### Optional Telegram Notifications
1. Create a bot with [@BotFather](https://t.me/BotFather) and obtain the token.
2. Add the bot to the desired chat(s) and send a message to establish the conversation.
3. Call `https://api.telegram.org/bot<token>/getUpdates` to read the `chat.id` values.

Create a `.env` file next to `Cargo.toml`:
```
# Single chat
# TELEGRAM_BOT_TOKEN=123456789:ABC...
# TELEGRAM_CHAT_ID=1853267645

# Multiple chats (comma separated)
TELEGRAM_BOT_TOKEN=123456789:ABC...
TELEGRAM_CHAT_IDS=-4950765653,1853267645
```

- `TELEGRAM_BOT_TOKEN` is required for sending.  
- Provide either `TELEGRAM_CHAT_IDS` (comma separated) or `TELEGRAM_CHAT_ID`.  
- If these variables are omitted or commented out, Telegram delivery is skipped automatically.

### Project Structure
```
src/
  api.rs        // Binance REST client helper
  lib.rs        // Library exports and shared error aliases
  main.rs       // Binary entry point
  monitor.rs    // Polling loop and timestamped logging
  telegram.rs   // Telegram configuration loader and sender
```

### Running
```
cargo run
```
Leave the process running to keep receiving updates. Stop with `Ctrl+C`.

### Notes
- The polling interval and symbol list live in `src/monitor.rs`; adjust as needed.
- Telegram errors are logged to stderr but do not terminate the monitor.
- Extend the crate by adding new modules under `src/` and exporting them in `src/lib.rs`.

## 中文

一个用 Rust 编写的 Binance 永续合约行情监控程序，默认轮询 BTC/ETH，对接 Telegram 机器人可发送提醒。

### 项目特点
- 定期请求 Binance 合约行情接口（`BTCUSDT`、`ETHUSDT`）。
- 每 5 秒在终端输出带时间戳的价格。
- 可选地把同一轮行情推送到多个 Telegram 私聊或群聊。
- 即使缺少 Telegram 配置或个别推送失败，也会继续运行。

### 环境要求
- 安装 Rust 工具链（推荐 Rust 1.75+）。
- 能访问 `https://fapi.binance.com`，如需 Telegram 推送还需访问 `https://api.telegram.org`。
- 使用 Telegram 推送时，需要机器人 Token 和目标 Chat ID。

### 快速开始
```bash
git clone <your-repo-url>
cd moniter_bn
cargo run
```
默认只向终端输出行情。

#### 配置 Telegram 推送（可选）
1. 通过 [@BotFather](https://t.me/BotFather) 创建机器人并获取 Token。
2. 把机器人拉进目标会话并发送任意消息建立联系。
3. 访问 `https://api.telegram.org/bot<token>/getUpdates` 获取 `chat.id`。

在项目根目录创建 `.env`：
```
# 单个会话
# TELEGRAM_BOT_TOKEN=123456789:ABC...
# TELEGRAM_CHAT_ID=1853267645

# 多个会话（逗号分隔）
TELEGRAM_BOT_TOKEN=123456789:ABC...
TELEGRAM_CHAT_IDS=-4950765653,1853267645
```

- `TELEGRAM_BOT_TOKEN` 为必填项。  
- `TELEGRAM_CHAT_IDS` 可列出多个 ID；若只用一个可改用 `TELEGRAM_CHAT_ID`。  
- 若缺省这些变量，程序会跳过 Telegram 推送。

### 项目结构
```
src/
  api.rs        // Binance REST 请求封装
  lib.rs        // 库入口及通用错误别名
  main.rs       // 二进制程序入口
  monitor.rs    // 行情轮询和日志输出
  telegram.rs   // Telegram 配置与发送逻辑
```

### 运行方式
```
cargo run
```
保持进程运行即可持续监听，按 `Ctrl+C` 停止。

### 说明
- 轮询间隔和交易对列表定义在 `src/monitor.rs`，可按需调整。
- Telegram 推送失败会打印错误但不会终止程序。
- 如需扩展功能，可在 `src/` 下增加模块并在 `src/lib.rs` 中导出。
