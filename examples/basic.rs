use seventv_badge_parser_rs::SevenTVBadgeFetcher;

#[tokio::main]
async fn main() -> Result<(), ()> {
    let fetcher = SevenTVBadgeFetcher::new().await.unwrap();

    println!("Colombia badge: {:?}", fetcher.get_url("Colombia", 4, None));

    Ok(())
}
