use std::time::{Duration, SystemTime, UNIX_EPOCH};

use libc::{self, time_t, tm};
use reqwest::Client;
use tokio::runtime::Builder;
use tokio::time::sleep;

use crate::api::fetch_price;
use crate::telegram::{TelegramConfig, send_message};

const SYMBOLS: &[&str] = &["BTCUSDT", "ETHUSDT"];
const POLL_INTERVAL: Duration = Duration::from_secs(5);

fn current_timestamp() -> String {
    let system_time = SystemTime::now();
    let duration = match system_time.duration_since(UNIX_EPOCH) {
        Ok(duration) => duration,
        Err(_) => return "Invalid timestamp".to_string(),
    };

    let raw: time_t = duration.as_secs() as time_t;
    let mut tm: tm = unsafe { std::mem::zeroed() };

    let tm_ptr = unsafe { libc::localtime_r(&raw as *const time_t, &mut tm as *mut tm) };
    if tm_ptr.is_null() {
        return duration.as_secs().to_string();
    }

    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec
    )
}

pub fn run_monitor() -> crate::DynResult<()> {
    let telegram_config = TelegramConfig::from_env()?;
    if telegram_config.is_none() {
        println!("Telegram configuration not found; notifications will be skipped.");
    }

    let runtime = Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|err| Box::new(err) as crate::DynError)?;

    runtime.block_on(async move {
        let client = Client::new();
        let telegram_config = telegram_config;
        println!("Start monitoring Binance BTCUSDT and ETHUSDT prices...");

        loop {
            let mut lines = Vec::new();

            for &symbol in SYMBOLS {
                match fetch_price(&client, symbol).await {
                    Ok(price) => {
                        let timestamp = current_timestamp();
                        let line = format!("[{}] {}: {:.2} USDT", timestamp, symbol, price);
                        println!("{line}");
                        lines.push(line);
                    }
                    Err(err) => eprintln!("Failed to fetch {symbol} price: {err}"),
                }
            }

            if !lines.is_empty() {
                let message = lines.join("\n");
                if let Some(config) = &telegram_config {
                    if let Err(err) = send_message(&client, config, &message).await {
                        eprintln!("Failed to send Telegram message: {err}");
                    }
                }
            }

            sleep(POLL_INTERVAL).await;
        }
    });

    Ok(())
}
