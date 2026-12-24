use std::error::Error;

use lib::doorbird_api::Doorbird;

/// Runs the sample favourite-write workflow.
///
/// # Errors
///
/// Returns an error when the DoorBird API request fails.
pub(super) async fn add_sample_favorite(doorbird: &Doorbird) -> Result<(), Box<dyn Error>> {
    let status = doorbird
        .add_favorite("http", "test title", "https://example.com", None)
        .await?;
    tracing::info!(status = %status, "sample favorite write completed");
    Ok(())
}
