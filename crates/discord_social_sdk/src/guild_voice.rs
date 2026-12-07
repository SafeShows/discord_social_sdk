//! Guild voice channels as seen by the connected Discord desktop client.
//!
//! Unlike [`Call`](crate::call::Call), which is voice the SDK itself runs, these
//! types describe voice channels in the user's Discord client: who is in a
//! channel, whether they are muted, and whether they are speaking. They are
//! fetched with
//! [`Client::guild_voice_channel`](crate::Client::guild_voice_channel) and kept
//! current with
//! [`Client::subscribe_guild_voice_channel`](crate::Client::subscribe_guild_voice_channel).

use crate::channel::GuildChannel;
use crate::enums::GuildVoiceSpeakingState;
use crate::handle::handle;
use crate::{span, string};
use discord_social_sdk_sys as sys;
use std::mem::MaybeUninit;

handle! {
    /// One member of a guild voice channel in the Discord desktop client.
    GuildVoiceMember(sys::Discord_DiscordClientGuildVoiceMember) {
        init: sys::Discord_DiscordClientGuildVoiceMember_Init,
        drop: sys::Discord_DiscordClientGuildVoiceMember_Drop,
        clone: sys::Discord_DiscordClientGuildVoiceMember_Clone,
    }
}

impl GuildVoiceMember {
    /// The member's user ID.
    pub fn user_id(&self) -> u64 {
        // SAFETY: a read-only getter on a live handle.
        unsafe { sys::Discord_DiscordClientGuildVoiceMember_UserId(self.raw_ptr()) }
    }

    /// Set [`user_id`](Self::user_id).
    pub fn set_user_id(&mut self, value: u64) {
        // SAFETY: a plain setter on a live handle.
        unsafe { sys::Discord_DiscordClientGuildVoiceMember_SetUserId(self.as_raw_mut(), value) }
    }

    /// The member's display name.
    pub fn display_name(&self) -> String {
        // SAFETY: the getter fills the out-parameter and transfers the buffer to us.
        unsafe {
            string::out(|out| {
                sys::Discord_DiscordClientGuildVoiceMember_DisplayName(self.raw_ptr(), out)
            })
        }
    }

    /// Set [`display_name`](Self::display_name).
    pub fn set_display_name(&mut self, value: &str) {
        // SAFETY: the SDK copies the string before returning.
        unsafe {
            sys::Discord_DiscordClientGuildVoiceMember_SetDisplayName(
                self.as_raw_mut(),
                string::borrow(value),
            )
        }
    }

    /// The member's username.
    pub fn username(&self) -> String {
        // SAFETY: the getter fills the out-parameter and transfers the buffer to us.
        unsafe {
            string::out(|out| sys::Discord_DiscordClientGuildVoiceMember_Username(self.raw_ptr(), out))
        }
    }

    /// Set [`username`](Self::username).
    pub fn set_username(&mut self, value: &str) {
        // SAFETY: the SDK copies the string before returning.
        unsafe {
            sys::Discord_DiscordClientGuildVoiceMember_SetUsername(
                self.as_raw_mut(),
                string::borrow(value),
            )
        }
    }

    /// The member's avatar hash, if they have one.
    pub fn avatar_hash(&self) -> Option<String> {
        // SAFETY: the out-parameter is initialised and owned by us only when the
        // call returns `true`.
        unsafe {
            string::out_opt(|out| {
                sys::Discord_DiscordClientGuildVoiceMember_AvatarHash(self.raw_ptr(), out)
            })
        }
    }

    /// Set [`avatar_hash`](Self::avatar_hash), or clear it with `None`.
    pub fn set_avatar_hash(&mut self, value: Option<&str>) {
        // SAFETY: the SDK copies the string; null clears the field.
        string::with_opt(value, |p| unsafe {
            sys::Discord_DiscordClientGuildVoiceMember_SetAvatarHash(self.as_raw_mut(), p)
        })
    }

    /// Whether the member is server-muted.
    pub fn mute(&self) -> bool {
        // SAFETY: a read-only getter on a live handle.
        unsafe { sys::Discord_DiscordClientGuildVoiceMember_Mute(self.raw_ptr()) }
    }

    /// Set [`mute`](Self::mute).
    pub fn set_mute(&mut self, value: bool) {
        // SAFETY: a plain setter on a live handle.
        unsafe { sys::Discord_DiscordClientGuildVoiceMember_SetMute(self.as_raw_mut(), value) }
    }

    /// Whether the member is server-deafened.
    pub fn deaf(&self) -> bool {
        // SAFETY: a read-only getter on a live handle.
        unsafe { sys::Discord_DiscordClientGuildVoiceMember_Deaf(self.raw_ptr()) }
    }

    /// Set [`deaf`](Self::deaf).
    pub fn set_deaf(&mut self, value: bool) {
        // SAFETY: a plain setter on a live handle.
        unsafe { sys::Discord_DiscordClientGuildVoiceMember_SetDeaf(self.as_raw_mut(), value) }
    }

    /// Whether the member has muted themselves.
    pub fn self_mute(&self) -> bool {
        // SAFETY: a read-only getter on a live handle.
        unsafe { sys::Discord_DiscordClientGuildVoiceMember_SelfMute(self.raw_ptr()) }
    }

    /// Set [`self_mute`](Self::self_mute).
    pub fn set_self_mute(&mut self, value: bool) {
        // SAFETY: a plain setter on a live handle.
        unsafe { sys::Discord_DiscordClientGuildVoiceMember_SetSelfMute(self.as_raw_mut(), value) }
    }

    /// Whether the member has deafened themselves.
    pub fn self_deaf(&self) -> bool {
        // SAFETY: a read-only getter on a live handle.
        unsafe { sys::Discord_DiscordClientGuildVoiceMember_SelfDeaf(self.raw_ptr()) }
    }

    /// Set [`self_deaf`](Self::self_deaf).
    pub fn set_self_deaf(&mut self, value: bool) {
        // SAFETY: a plain setter on a live handle.
        unsafe { sys::Discord_DiscordClientGuildVoiceMember_SetSelfDeaf(self.as_raw_mut(), value) }
    }

    /// Whether the member is speaking.
    pub fn speaking(&self) -> GuildVoiceSpeakingState {
        // SAFETY: a read-only getter on a live handle.
        GuildVoiceSpeakingState::from_raw(unsafe {
            sys::Discord_DiscordClientGuildVoiceMember_Speaking(self.raw_ptr())
        })
    }

    /// Set [`speaking`](Self::speaking).
    pub fn set_speaking(&mut self, value: GuildVoiceSpeakingState) {
        // SAFETY: a plain setter on a live handle.
        unsafe {
            sys::Discord_DiscordClientGuildVoiceMember_SetSpeaking(
                self.as_raw_mut(),
                value.into_raw(),
            )
        }
    }
}

impl std::fmt::Debug for GuildVoiceMember {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GuildVoiceMember")
            .field("user_id", &self.user_id())
            .field("display_name", &self.display_name())
            .field("username", &self.username())
            .field("mute", &self.mute())
            .field("deaf", &self.deaf())
            .field("self_mute", &self.self_mute())
            .field("self_deaf", &self.self_deaf())
            .field("speaking", &self.speaking())
            .finish()
    }
}

handle! {
    /// The state of one guild voice channel in the Discord desktop client.
    ///
    /// The SDK exposes no constructor for this type; it arrives from
    /// [`Client::guild_voice_channel`](crate::Client::guild_voice_channel).
    GuildVoiceSnapshot(sys::Discord_DiscordClientGuildVoiceSnapshot) {
        drop: sys::Discord_DiscordClientGuildVoiceSnapshot_Drop,
        clone: sys::Discord_DiscordClientGuildVoiceSnapshot_Clone,
    }
}

impl GuildVoiceSnapshot {
    /// The members currently in the channel.
    pub fn members(&self) -> Vec<GuildVoiceMember> {
        // SAFETY: the getter fills the span and transfers the array and its
        // elements to us.
        unsafe {
            span::out(
                |out| sys::Discord_DiscordClientGuildVoiceSnapshot_Members(self.raw_ptr(), out),
                |raw| GuildVoiceMember::from_raw(raw),
            )
        }
    }

    /// The voice channel itself.
    pub fn channel(&self) -> GuildChannel {
        let mut raw = MaybeUninit::<sys::Discord_GuildChannel>::uninit();
        // SAFETY: the getter fully initialises the out-parameter and transfers it.
        unsafe {
            sys::Discord_DiscordClientGuildVoiceSnapshot_Channel(self.raw_ptr(), raw.as_mut_ptr());
            GuildChannel::from_raw(raw.assume_init())
        }
    }

    /// Set [`channel`](Self::channel).
    pub fn set_channel(&mut self, value: &GuildChannel) {
        // SAFETY: the SDK copies the handle during the call.
        unsafe {
            sys::Discord_DiscordClientGuildVoiceSnapshot_SetChannel(
                self.as_raw_mut(),
                value.raw_ptr(),
            )
        }
    }

    /// Whether this is the channel the user is connected to in the Discord client.
    pub fn selected(&self) -> bool {
        // SAFETY: a read-only getter on a live handle.
        unsafe { sys::Discord_DiscordClientGuildVoiceSnapshot_Selected(self.raw_ptr()) }
    }

    /// Set [`selected`](Self::selected).
    pub fn set_selected(&mut self, value: bool) {
        // SAFETY: a plain setter on a live handle.
        unsafe { sys::Discord_DiscordClientGuildVoiceSnapshot_SetSelected(self.as_raw_mut(), value) }
    }

    /// Whether speaking state is available for this channel's members.
    pub fn speaking_available(&self) -> bool {
        // SAFETY: a read-only getter on a live handle.
        unsafe { sys::Discord_DiscordClientGuildVoiceSnapshot_SpeakingAvailable(self.raw_ptr()) }
    }

    /// Set [`speaking_available`](Self::speaking_available).
    pub fn set_speaking_available(&mut self, value: bool) {
        // SAFETY: a plain setter on a live handle.
        unsafe {
            sys::Discord_DiscordClientGuildVoiceSnapshot_SetSpeakingAvailable(
                self.as_raw_mut(),
                value,
            )
        }
    }
}

impl std::fmt::Debug for GuildVoiceSnapshot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GuildVoiceSnapshot")
            .field("channel", &self.channel())
            .field("selected", &self.selected())
            .field("speaking_available", &self.speaking_available())
            .field("members", &self.members())
            .finish()
    }
}
