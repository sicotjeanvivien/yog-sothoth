use serde::de::DeserializeOwned;
use utoipa::ToSchema;
use yog_core::domain::Window;

/// The window of an event list, whose variants are the windows it serves: the contract, the refusal
/// and the cursor's bound read this one type.
pub(crate) trait EventsWindow: Into<Window> + Default + DeserializeOwned + ToSchema {
    /// The widest window the list serves.
    const LONGEST: Window;
}
