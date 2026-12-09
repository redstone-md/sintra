//! `sintra check-config`.

use sintra_config::Config;
use std::path::Path;

pub fn run(path: &Path) -> anyhow::Result<()> {
    let config = Config::load(path)?;
    println!("config ok: {}", path.display());
    println!("profile: {:?}", config.profile);
    let providers: Vec<&str> = config
        .llm
        .providers
        .iter()
        .map(|p| p.name.as_str())
        .collect();
    println!("llm chain: {}", providers.join(" -> "));
    println!("listen: {:?}", config.voice.listen);
    println!("music sources: {:?}", config.music.sources);
    for provider in &config.llm.providers {
        if let Some(var) = &provider.api_key_env
            && std::env::var_os(var).is_none()
        {
            println!(
                "warning: {} is not set; provider {} will fail",
                var, provider.name
            );
        }
    }
    Ok(())
}
