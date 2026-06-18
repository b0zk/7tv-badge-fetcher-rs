use std::{sync::Arc, time::Duration};

use moka::sync::Cache;
use reqwest::Client;
use serde::Deserialize;
use serde_json::{Number, json};

#[derive(Clone, Debug, Deserialize)]
pub struct SevenTVBadge {
    id: String,
    description: String,
    name: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BadgeImages {
    url: String,
}

pub struct SevenTVBadgeFetcher {
    cache: Cache<String, Arc<SevenTVBadge>>,
    client: Client,
}

#[derive(Clone, Debug, Deserialize)]
struct GraphQLResponse {
    data: BadgesWrapper,
}

#[derive(Clone, Debug, Deserialize)]
struct BadgesWrapper {
    badges: InnerBadges,
}

#[derive(Clone, Debug, Deserialize)]
struct InnerBadges {
    badges: Vec<SevenTVBadge>,
}

pub enum ImageFormats {
    Avif,
    Gif,
    Webp,
}

impl SevenTVBadgeFetcher {
    pub async fn new() -> Result<Self, reqwest::Error> {
        let query = r#"
            query MyQuery {
                badges {
                    badges {
                    images { url }
                        id
                        description
                        name
                    }
                }
            }
        "#;

        let client = Client::new();

        let response = client
            .post("https://7tv.io/v4/gql")
            .json(&json!({
                "query": query,
                "variables": {},
                "operationName": "MyQuery"
            }))
            .send()
            .await?
            .error_for_status()?;

        println!("status: {}", response.status().to_string());

        let parsed: GraphQLResponse = response.json().await?;

        let cache = Cache::builder()
            .max_capacity(10_000)
            .time_to_live(Duration::from_secs(60 * 60 * 12))
            .build();

        for badge in &parsed.data.badges.badges {
            cache.insert(badge.name.clone(), Arc::new(badge.clone()));
        }

        println!("Parsed data: {:#?}", parsed.data.badges.badges);

        Ok(Self { cache, client })
    }

    pub fn get(&self, key: &str) -> Option<Arc<SevenTVBadge>> {
        self.cache.get(key)
    }

    pub fn get_url(&self, key: &str, size: i32, format: Option<ImageFormats>) -> Option<String> {
        let badge = self.cache.get(key)?;

        let format_str = match format.unwrap_or(ImageFormats::Avif) {
            ImageFormats::Avif => "avif",
            ImageFormats::Webp => "webp",
            ImageFormats::Gif => "gif",
        };

        Some(format!(
            "https://cdn.7tv.app/badge/{}/{}x.{}",
            badge.id, size, format_str
        ))
    }
}
