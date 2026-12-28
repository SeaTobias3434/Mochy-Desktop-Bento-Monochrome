use mochy_core::{library::Library, link::LinkHub, local::LocalMusic, profiles};
#[tokio::main]
async fn main() -> Result<(), String> {
    let dir = profiles::active_data_dir();
    if dir != profiles::base_dir()
        || !dir.join("Library.json").is_file()
        || !dir.join("Link.json").is_file()
    {
        return Err("Unexpected profile".into());
    }
    let hub = LinkHub::new(
        Library::open(dir.join("Library.json")),
        LocalMusic::new(&dir),
    );
    if !hub.state().await.devices.is_empty() {
        return Err("Already linked".into());
    }
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).unwrap();
    let (host, code) = line.trim().split_once(' ').ok_or("No pairing details")?;
    let device = hub.pair(None, Some(host.into()), code.into()).await?;
    println!("Paired, live={}", device.live);
    for _ in 0..60 {
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        if let Some(d) = hub.state().await.devices.first() {
            if d.last_sync_at > 0 {
                println!("Synced, files={}", d.file_count);
                return Ok(());
            }
        }
    }
    Err("Waiting for first sync".into())
}
