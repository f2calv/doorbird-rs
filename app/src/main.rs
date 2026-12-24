use std::error::Error;

mod configuration;
mod telemetry;
mod worker;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    telemetry::init()?;

    let doorbird_config = configuration::get_doorbird_config()?;

    tracing::debug!("application started");

    let doorbird = lib::doorbird_api::Doorbird::try_new(doorbird_config)?;
    worker::add_sample_favorite(&doorbird).await?;
    Ok(())
}
