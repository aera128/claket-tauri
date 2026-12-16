//! Crate-level error type shared by the audio engine and Tauri commands.

use std::io;

use thiserror::Error;

/// Errors returned by the Claket backend.
///
/// Internal helpers return `Result<T, AppError>`. Tauri commands keep a
/// `Result<T, String>` signature so the frontend receives plain error messages
/// (see `From<AppError> for String`).
#[derive(Debug, Error)]
pub enum AppError {
    /// The audio file could not be opened.
    #[error("Failed to open audio file: {0}")]
    OpenFile(#[from] io::Error),

    /// The Opus decoder could not be initialised.
    #[error("Failed to create Opus decoder: {0}")]
    OpusDecoder(String),

    /// Symphonia could not probe the container format.
    #[error("Unsupported format: {0}")]
    UnsupportedFormat(String),

    /// The container has no decodable audio track.
    #[error(
        "No supported audio track found. Supported codecs: MP3, FLAC, Vorbis, AAC, ALAC, WAV, PCM"
    )]
    NoSupportedTrack,

    /// The file uses a codec Symphonia cannot decode.
    #[error("Unsupported codec '{codec}'. Supported: MP3, FLAC, Vorbis, AAC, ALAC, WAV, PCM")]
    UnsupportedCodec {
        /// Name of the detected codec.
        codec: String,
    },

    /// Enumerating output devices failed.
    #[error("Failed to enumerate audio devices: {0}")]
    DeviceEnumeration(String),

    /// The requested output device does not exist.
    #[error("Audio device not found: {0}")]
    DeviceNotFound(String),

    /// Creating the output stream failed.
    #[error("Failed to create audio stream: {0}")]
    StreamCreation(String),

    /// A mutex guarding backend state was poisoned.
    #[error("Internal audio state lock poisoned: {0}")]
    LockPoisoned(&'static str),

    /// No active playback instance matches the id.
    #[error("Instance not found: {0}")]
    InstanceNotFound(u32),

    /// The source file does not exist.
    #[error("Source file does not exist: {0}")]
    SourceNotFound(String),

    /// The source path has no usable UTF-8 file name.
    #[error("Invalid file name: {0}")]
    InvalidFileName(String),

    /// The application data directory could not be resolved.
    #[error("Failed to get app data dir: {0}")]
    AppDataDir(String),

    /// The sounds directory could not be created.
    #[error("Failed to create sounds directory: {0}")]
    CreateSoundsDir(#[source] io::Error),

    /// Copying a sound into the library failed.
    #[error("Failed to copy file: {0}")]
    CopyFile(#[source] io::Error),

    /// Deleting a sound from the library failed.
    #[error("Failed to delete file: {0}")]
    DeleteFile(#[source] io::Error),

    /// A global shortcut string could not be parsed.
    #[error("Invalid shortcut: {0}")]
    InvalidShortcut(String),

    /// Registering a global shortcut failed.
    #[error("Failed to register shortcut: {0}")]
    RegisterShortcut(String),

    /// Unregistering a global shortcut failed.
    #[error("Failed to unregister shortcut: {0}")]
    UnregisterShortcut(String),
}

impl From<AppError> for String {
    fn from(error: AppError) -> Self {
        error.to_string()
    }
}
