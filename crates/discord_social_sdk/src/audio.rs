//! Audio devices and voice activity detection settings.
//!
//! Discord initialises its audio engine with the system default input and
//! output devices. [`AudioDevice`] describes one such device — the `Client`
//! enumerates them and accepts an [`AudioDevice::id`] to switch to a different
//! one.
//!
//! [`VadThresholdSettings`] describes how sensitive voice auto detection is when
//! deciding whether the user's microphone is picking up speech. It is read back
//! from a call with [`Call::vad_threshold`](crate::call::Call::vad_threshold)
//! and configured with
//! [`Call::set_vad_threshold`](crate::call::Call::set_vad_threshold).
//!
//! [`VoiceSettings`] is a snapshot of the user's voice settings in the connected
//! Discord desktop client, fetched with
//! [`Client::voice_settings`](crate::Client::voice_settings).

use discord_social_sdk_sys as sys;

use crate::enums::VoiceInputModeType;
use crate::handle::handle;
use crate::string;

handle! {
    /// A single input or output audio device available to the user.
    ///
    /// Discord initialises the audio engine with the system default input and
    /// output devices. You can change the device through the `Client` by passing
    /// the [`id`](AudioDevice::id) of the desired audio device.
    ///
    /// The SDK exposes no constructor for this type, so instances only arrive
    /// from the `Client`'s device enumeration callbacks.
    AudioDevice(sys::Discord_AudioDevice) {
        drop: sys::Discord_AudioDevice_Drop,
        clone: sys::Discord_AudioDevice_Clone,
    }
}

impl AudioDevice {
    /// The ID of the audio device.
    ///
    /// This is the value to hand back to the `Client` when selecting a device.
    pub fn id(&self) -> String {
        // SAFETY: the getter fills the out-parameter and transfers the buffer to us.
        unsafe { string::out(|out| sys::Discord_AudioDevice_Id(self.raw_ptr(), out)) }
    }

    /// Set the ID of the audio device.
    pub fn set_id(&mut self, value: &str) {
        // SAFETY: the SDK copies the string before returning, so borrowing is sound.
        unsafe { sys::Discord_AudioDevice_SetId(self.as_raw_mut(), string::borrow(value)) }
    }

    /// The display name of the audio device.
    pub fn name(&self) -> String {
        // SAFETY: the getter fills the out-parameter and transfers the buffer to us.
        unsafe { string::out(|out| sys::Discord_AudioDevice_Name(self.raw_ptr(), out)) }
    }

    /// Set the display name of the audio device.
    pub fn set_name(&mut self, value: &str) {
        // SAFETY: the SDK copies the string before returning, so borrowing is sound.
        unsafe { sys::Discord_AudioDevice_SetName(self.as_raw_mut(), string::borrow(value)) }
    }

    /// Whether the audio device is the system default device.
    pub fn is_default(&self) -> bool {
        // SAFETY: a read-only getter on a live handle.
        unsafe { sys::Discord_AudioDevice_IsDefault(self.raw_ptr()) }
    }

    /// Set whether the audio device is the system default device.
    pub fn set_is_default(&mut self, value: bool) {
        // SAFETY: a plain setter on a live handle.
        unsafe { sys::Discord_AudioDevice_SetIsDefault(self.as_raw_mut(), value) }
    }
}

/// Compares the ID of two audio devices for equality.
impl PartialEq for AudioDevice {
    fn eq(&self, other: &Self) -> bool {
        // SAFETY: both handles are live and the SDK only reads through them.
        unsafe { sys::Discord_AudioDevice_Equals(self.raw_ptr(), other.as_raw()) }
    }
}

impl Eq for AudioDevice {}

impl std::fmt::Debug for AudioDevice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AudioDevice")
            .field("id", &self.id())
            .field("name", &self.name())
            .field("is_default", &self.is_default())
            .finish()
    }
}

handle! {
    /// Settings for the voice auto detection threshold used to pick up activity
    /// from a user's microphone.
    ///
    /// Obtained from [`Call::vad_threshold`](crate::call::Call::vad_threshold).
    /// The SDK exposes neither a constructor nor a clone for this type; to
    /// change a call's configuration use
    /// [`Call::set_vad_threshold`](crate::call::Call::set_vad_threshold) rather
    /// than mutating a settings object read back from a call.
    VadThresholdSettings(sys::Discord_VADThresholdSettings) {
        drop: sys::Discord_VADThresholdSettings_Drop,
    }
}

impl VadThresholdSettings {
    /// The current voice auto detection threshold value.
    ///
    /// Has a range of `-100` to `0` and defaults to `-60`.
    pub fn vad_threshold(&self) -> f32 {
        // SAFETY: a read-only getter on a live handle.
        unsafe { sys::Discord_VADThresholdSettings_VadThreshold(self.raw_ptr()) }
    }

    /// Set the voice auto detection threshold value.
    ///
    /// Has a range of `-100` to `0` and defaults to `-60`.
    pub fn set_vad_threshold(&mut self, value: f32) {
        // SAFETY: a plain setter on a live handle.
        unsafe { sys::Discord_VADThresholdSettings_SetVadThreshold(self.as_raw_mut(), value) }
    }

    /// Whether Discord is currently automatically setting and detecting the
    /// appropriate threshold to use.
    pub fn automatic(&self) -> bool {
        // SAFETY: a read-only getter on a live handle.
        unsafe { sys::Discord_VADThresholdSettings_Automatic(self.raw_ptr()) }
    }

    /// Set whether Discord automatically detects the appropriate threshold.
    pub fn set_automatic(&mut self, value: bool) {
        // SAFETY: a plain setter on a live handle.
        unsafe { sys::Discord_VADThresholdSettings_SetAutomatic(self.as_raw_mut(), value) }
    }
}

impl std::fmt::Debug for VadThresholdSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VadThresholdSettings")
            .field("automatic", &self.automatic())
            .field("vad_threshold", &self.vad_threshold())
            .finish()
    }
}

handle! {
    /// A read-only snapshot of the user's voice settings in the connected
    /// Discord desktop client.
    ///
    /// These belong to the Discord client, not to any individual
    /// [`Call`](crate::call::Call). Changing a field here changes only this
    /// copy; it is not sent back to Discord.
    VoiceSettings(sys::Discord_VoiceSettings) {
        drop: sys::Discord_VoiceSettings_Drop,
        clone: sys::Discord_VoiceSettings_Clone,
    }
}

impl VoiceSettings {
    /// Whether the user is self-muted.
    pub fn self_mute(&self) -> bool {
        // SAFETY: a read-only getter on a live handle.
        unsafe { sys::Discord_VoiceSettings_SelfMute(self.raw_ptr()) }
    }

    /// Set [`self_mute`](Self::self_mute) on this copy.
    pub fn set_self_mute(&mut self, value: bool) {
        // SAFETY: a plain setter on a live handle.
        unsafe { sys::Discord_VoiceSettings_SetSelfMute(self.as_raw_mut(), value) }
    }

    /// Whether the user is self-deafened.
    pub fn self_deaf(&self) -> bool {
        // SAFETY: a read-only getter on a live handle.
        unsafe { sys::Discord_VoiceSettings_SelfDeaf(self.raw_ptr()) }
    }

    /// Set [`self_deaf`](Self::self_deaf) on this copy.
    pub fn set_self_deaf(&mut self, value: bool) {
        // SAFETY: a plain setter on a live handle.
        unsafe { sys::Discord_VoiceSettings_SetSelfDeaf(self.as_raw_mut(), value) }
    }

    /// Microphone volume, from 0 to 100.
    pub fn input_volume(&self) -> f32 {
        // SAFETY: a read-only getter on a live handle.
        unsafe { sys::Discord_VoiceSettings_InputVolume(self.raw_ptr()) }
    }

    /// Set [`input_volume`](Self::input_volume) on this copy.
    pub fn set_input_volume(&mut self, value: f32) {
        // SAFETY: a plain setter on a live handle.
        unsafe { sys::Discord_VoiceSettings_SetInputVolume(self.as_raw_mut(), value) }
    }

    /// Speaker volume, from 0 to 200.
    pub fn output_volume(&self) -> f32 {
        // SAFETY: a read-only getter on a live handle.
        unsafe { sys::Discord_VoiceSettings_OutputVolume(self.raw_ptr()) }
    }

    /// Set [`output_volume`](Self::output_volume) on this copy.
    pub fn set_output_volume(&mut self, value: f32) {
        // SAFETY: a plain setter on a live handle.
        unsafe { sys::Discord_VoiceSettings_SetOutputVolume(self.as_raw_mut(), value) }
    }

    /// Whether automatic gain control is on.
    pub fn automatic_gain_control(&self) -> bool {
        // SAFETY: a read-only getter on a live handle.
        unsafe { sys::Discord_VoiceSettings_AutomaticGainControl(self.raw_ptr()) }
    }

    /// Set [`automatic_gain_control`](Self::automatic_gain_control) on this copy.
    pub fn set_automatic_gain_control(&mut self, value: bool) {
        // SAFETY: a plain setter on a live handle.
        unsafe { sys::Discord_VoiceSettings_SetAutomaticGainControl(self.as_raw_mut(), value) }
    }

    /// Whether echo cancellation is on.
    pub fn echo_cancellation(&self) -> bool {
        // SAFETY: a read-only getter on a live handle.
        unsafe { sys::Discord_VoiceSettings_EchoCancellation(self.raw_ptr()) }
    }

    /// Set [`echo_cancellation`](Self::echo_cancellation) on this copy.
    pub fn set_echo_cancellation(&mut self, value: bool) {
        // SAFETY: a plain setter on a live handle.
        unsafe { sys::Discord_VoiceSettings_SetEchoCancellation(self.as_raw_mut(), value) }
    }

    /// Whether noise suppression is on.
    pub fn noise_suppression(&self) -> bool {
        // SAFETY: a read-only getter on a live handle.
        unsafe { sys::Discord_VoiceSettings_NoiseSuppression(self.raw_ptr()) }
    }

    /// Set [`noise_suppression`](Self::noise_suppression) on this copy.
    pub fn set_noise_suppression(&mut self, value: bool) {
        // SAFETY: a plain setter on a live handle.
        unsafe { sys::Discord_VoiceSettings_SetNoiseSuppression(self.as_raw_mut(), value) }
    }

    /// Whether Krisp noise cancellation is on.
    pub fn noise_cancellation(&self) -> bool {
        // SAFETY: a read-only getter on a live handle.
        unsafe { sys::Discord_VoiceSettings_NoiseCancellation(self.raw_ptr()) }
    }

    /// Set [`noise_cancellation`](Self::noise_cancellation) on this copy.
    pub fn set_noise_cancellation(&mut self, value: bool) {
        // SAFETY: a plain setter on a live handle.
        unsafe { sys::Discord_VoiceSettings_SetNoiseCancellation(self.as_raw_mut(), value) }
    }

    /// When the client transmits microphone audio.
    pub fn input_mode(&self) -> VoiceInputModeType {
        // SAFETY: a read-only getter on a live handle.
        VoiceInputModeType::from_raw(unsafe { sys::Discord_VoiceSettings_InputMode(self.raw_ptr()) })
    }

    /// Set [`input_mode`](Self::input_mode) on this copy.
    pub fn set_input_mode(&mut self, value: VoiceInputModeType) {
        // SAFETY: a plain setter on a live handle.
        unsafe { sys::Discord_VoiceSettings_SetInputMode(self.as_raw_mut(), value.into_raw()) }
    }

    /// Display string for the push-to-talk key, such as `"SHIFT + F"`.
    ///
    /// Empty when nothing is bound.
    pub fn ptt_key(&self) -> String {
        // SAFETY: the getter fills the out-parameter and transfers the buffer to us.
        unsafe { string::out(|out| sys::Discord_VoiceSettings_PttKey(self.raw_ptr(), out)) }
    }

    /// Set [`ptt_key`](Self::ptt_key) on this copy.
    pub fn set_ptt_key(&mut self, value: &str) {
        // SAFETY: the SDK copies the string before returning, so borrowing is sound.
        unsafe { sys::Discord_VoiceSettings_SetPttKey(self.as_raw_mut(), string::borrow(value)) }
    }
}

impl std::fmt::Debug for VoiceSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VoiceSettings")
            .field("self_mute", &self.self_mute())
            .field("self_deaf", &self.self_deaf())
            .field("input_mode", &self.input_mode())
            .field("ptt_key", &self.ptt_key())
            .field("input_volume", &self.input_volume())
            .field("output_volume", &self.output_volume())
            .field("automatic_gain_control", &self.automatic_gain_control())
            .field("echo_cancellation", &self.echo_cancellation())
            .field("noise_suppression", &self.noise_suppression())
            .field("noise_cancellation", &self.noise_cancellation())
            .finish()
    }
}
