use scraper::{Html, Selector};
use serde::Deserialize;
use std::time::Duration;

#[allow(dead_code)]
pub struct ListingEvent {
    pub exchange: String,
    pub symbol: String,
    pub title: String,
    pub discovered_at: chrono::DateTime<chrono::Local>,
}

#[derive(Deserialize)]
struct BinanceCatalogResponse {
    data: BinanceCatalogData,
}

#[derive(Deserialize)]
struct BinanceCatalogData {
    articles: Vec<BinanceArticle>,
}

#[derive(Deserialize)]
struct BinanceArticle {
    title: String,
}

pub struct MEVScout {
    client: reqwest::Client,
    last_binance_article: String,
    last_mexc_article: String,
}

impl MEVScout {
    pub fn new() -> Self {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(reqwest::header::USER_AGENT, reqwest::header::HeaderValue::from_static("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36"));

        Self {
            client: reqwest::Client::builder()
                .default_headers(headers)
                .timeout(Duration::from_secs(5))
                .build()
                .unwrap(),
            last_binance_article: String::new(),
            last_mexc_article: String::new(),
        }
    }

    pub async fn check_binance(&mut self) -> Vec<ListingEvent> {
        let url = "https://www.binance.com/bapi/composite/v1/public/cms/article/catalog/list?catalogId=48&pageNo=1&pageSize=5";
        let mut events = Vec::new();

        if let Ok(resp) = self.client.get(url).send().await {
            if let Ok(json) = resp.json::<BinanceCatalogResponse>().await {
                if let Some(latest) = json.data.articles.first() {
                    if latest.title != self.last_binance_article {
                        println!("🚀 [SCOUT] New Binance Article: {}", latest.title);
                        self.last_binance_article = latest.title.clone();

                        if latest.title.to_uppercase().contains("LIST") {
                            events.push(ListingEvent {
                                exchange: "Binance".to_string(),
                                symbol: "PENDING".to_string(),
                                title: latest.title.clone(),
                                discovered_at: chrono::Local::now(),
                            });
                        }
                    }
                }
            }
        }
        events
    }

    pub async fn check_mexc(&mut self) -> Vec<ListingEvent> {
        let url = "https://www.mexc.com/support/sections/360000547811-New-Listings";
        let mut events = Vec::new();

        if let Ok(resp) = self.client.get(url).send().await {
            if let Ok(html_content) = resp.text().await {
                let document = Html::parse_document(&html_content);
                let selector = Selector::parse("li.article-list-item a").unwrap();

                if let Some(first_article) = document.select(&selector).next() {
                    let title = first_article
                        .text()
                        .collect::<Vec<_>>()
                        .join(" ")
                        .trim()
                        .to_string();

                    if title != self.last_mexc_article && !title.is_empty() {
                        println!("🚀 [SCOUT] New MEXC Article: {}", title);
                        self.last_mexc_article = title.clone();

                        if title.to_uppercase().contains("LIST") {
                            events.push(ListingEvent {
                                exchange: "MEXC".to_string(),
                                symbol: "PENDING".to_string(),
                                title,
                                discovered_at: chrono::Local::now(),
                            });
                        }
                    }
                }
            }
        }
        events
    }
}
