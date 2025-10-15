use reqwest::Client;
use serde::Deserialize;

const BINANCE_API_URL: &str = "https://fapi.binance.com/fapi/v1/ticker/price";

#[derive(Deserialize)]
pub struct BinancePrice {
    pub symbol: String,
    pub price: String,
}

pub async fn fetch_price(client: &Client, symbol: &str) -> crate::DynResult<f64> {
    let response = client
        .get(BINANCE_API_URL)
        .query(&[("symbol", symbol)])
        .send()
        .await?
        .error_for_status()?
        .json::<BinancePrice>()
        .await?;

    let price = response
        .price
        .parse::<f64>()
        .map_err(|err| Box::new(err) as crate::DynError)?;

    Ok(price)
}
