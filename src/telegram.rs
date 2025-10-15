use std::env;

use reqwest::Client;
use serde::Serialize;

#[derive(Clone)]
pub struct TelegramConfig {
    pub bot_token: String,
    pub chat_ids: Vec<String>,
}

impl TelegramConfig {
    pub fn from_env() -> crate::DynResult<Option<Self>> {
        dotenvy::dotenv().ok();

        let bot_token = match env::var("TELEGRAM_BOT_TOKEN") {
            Ok(value) if !value.trim().is_empty() => value,
            _ => return Ok(None),
        };

        let chat_ids = match env::var("TELEGRAM_CHAT_IDS") {
            Ok(list) => {
                let ids: Vec<String> = list
                    .split(',')
                    .map(|id| id.trim())
                    .filter(|id| !id.is_empty())
                    .map(|id| id.to_string())
                    .collect();

                if ids.is_empty() {
                    return Err(Box::new(std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        "TELEGRAM_CHAT_IDS is empty",
                    )));
                }
                ids
            }
            Err(_) => match env::var("TELEGRAM_CHAT_ID") {
                Ok(single) if !single.trim().is_empty() => vec![single],
                Ok(_) => {
                    return Err(Box::new(std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        "TELEGRAM_CHAT_ID is empty",
                    )));
                }
                Err(_) => return Ok(None),
            },
        };

        Ok(Some(Self {
            bot_token,
            chat_ids,
        }))
    }

    fn api_url(&self) -> String {
        format!("https://api.telegram.org/bot{}/sendMessage", self.bot_token)
    }
}

#[derive(Serialize)]
struct SendMessageRequest<'a> {
    chat_id: &'a str,
    text: &'a str,
}

pub async fn send_message(
    client: &Client,
    config: &TelegramConfig,
    text: &str,
) -> crate::DynResult<()> {
    if text.trim().is_empty() {
        return Ok(());
    }

    let url = config.api_url();
    let mut last_error: Option<crate::DynError> = None;

    for chat_id in &config.chat_ids {
        let payload = SendMessageRequest { chat_id, text };

        let result = client
            .post(&url)
            .json(&payload)
            .send()
            .await
            .and_then(|response| response.error_for_status());

        if let Err(err) = result {
            last_error = Some(Box::new(err));
        }
    }

    if let Some(err) = last_error {
        return Err(err);
    }

    Ok(())
}
