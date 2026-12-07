//! Guild voice channels in the connected Discord desktop client.
//!
//! These methods observe and control voice in the user's *Discord client*, not
//! voice run by the SDK itself (for that, see [`Client::start_call`]). They need
//! a running Discord desktop client and the communication scopes from
//! [`Client::default_communication_scopes`]; presence-only access is not enough.
//!
//! # Observing a channel
//!
//! [`Client::guild_voice_channel`] returns a one-off [`GuildVoiceSnapshot`].
//! To follow changes, call [`Client::subscribe_guild_voice_channel`] and install
//! the `on_guild_voice_*` handlers; they receive `(channel_id, user_id)` and the
//! snapshot can be fetched again for detail. A subscription that ends on its own
//! is reported through [`Client::on_guild_voice_channel_error`].

use super::Client;
use crate::channel::GuildChannel;
use crate::error::{Result, to_result};
use crate::guild_voice::GuildVoiceSnapshot;
use crate::{callback, span, string};
use discord_social_sdk_sys as sys;
use std::ffi::c_void;

/// Trampoline for the operations that report only success or failure.
unsafe extern "C" fn result_tramp<F>(result: *mut sys::Discord_ClientResult, userdata: *mut c_void)
where
    F: FnOnce(Result<()>) + 'static,
{
    // SAFETY: `userdata` is the boxed `F` installed alongside this trampoline.
    unsafe { callback::dispatch_once::<F>(userdata, |f| f(to_result(result))) }
}

/// Trampoline shared by the six `(channel_id, user_id)` member events.
unsafe extern "C" fn member_tramp<F>(channel_id: u64, user_id: u64, userdata: *mut c_void)
where
    F: FnMut(u64, u64) + 'static,
{
    // SAFETY: `userdata` is the boxed `F` installed alongside this trampoline.
    unsafe { callback::dispatch_mut::<F>(userdata, |f| f(channel_id, user_id)) }
}

/// The `Set*Callback` functions for the member events all share one signature.
type MemberSetter = unsafe extern "C" fn(
    *mut sys::Discord_Client,
    Option<unsafe extern "C" fn(u64, u64, *mut c_void)>,
    sys::Discord_FreeFn,
    *mut c_void,
);

impl Client {
    /// Asynchronously fetch the current state of a guild voice channel.
    ///
    /// Works for channels that are not subscribed to; they are fetched on demand.
    ///
    /// Completes through [`run_callbacks`](crate::run_callbacks).
    pub fn guild_voice_channel<F>(&mut self, channel_id: u64, callback: F)
    where
        F: FnOnce(Result<GuildVoiceSnapshot>) + 'static,
    {
        unsafe extern "C" fn tramp<F>(
            result: *mut sys::Discord_ClientResult,
            snapshot: *mut sys::Discord_DiscordClientGuildVoiceSnapshot,
            userdata: *mut c_void,
        ) where
            F: FnOnce(Result<GuildVoiceSnapshot>) + 'static,
        {
            // SAFETY: `userdata` is the boxed `F`. The snapshot is owned by us —
            // the C++ wrapper adopts `*snapshot` as owned — and is claimed before
            // the result is inspected so a failed request does not leak it.
            unsafe {
                callback::dispatch_once::<F>(userdata, |f| {
                    let snapshot = GuildVoiceSnapshot::from_raw(std::ptr::read(snapshot));
                    f(to_result(result).map(|()| snapshot))
                })
            }
        }
        // SAFETY: the SDK owns the boxed closure and frees it via `free_fn`.
        unsafe {
            sys::Discord_Client_GetDiscordClientGuildVoiceChannel(
                self.as_raw_mut(),
                channel_id,
                Some(tramp::<F>),
                callback::free_fn::<Option<F>>(),
                callback::once_userdata(callback),
            )
        }
    }

    /// Asynchronously list the voice channels in `guild_id`.
    ///
    /// Completes through [`run_callbacks`](crate::run_callbacks).
    pub fn guild_voice_channels<F>(&mut self, guild_id: u64, callback: F)
    where
        F: FnOnce(Result<Vec<GuildChannel>>) + 'static,
    {
        unsafe extern "C" fn tramp<F>(
            result: *mut sys::Discord_ClientResult,
            channels: sys::Discord_GuildChannelSpan,
            userdata: *mut c_void,
        ) where
            F: FnOnce(Result<Vec<GuildChannel>>) + 'static,
        {
            // SAFETY: the span and its elements are transferred to us; claimed
            // before the result is inspected so a failure does not leak them.
            unsafe {
                callback::dispatch_once::<F>(userdata, |f| {
                    let channels = span::take(channels, |raw| GuildChannel::from_raw(raw));
                    f(to_result(result).map(|()| channels))
                })
            }
        }
        // SAFETY: the SDK owns the boxed closure and frees it via `free_fn`.
        unsafe {
            sys::Discord_Client_GetDiscordClientGuildVoiceChannels(
                self.as_raw_mut(),
                guild_id,
                Some(tramp::<F>),
                callback::free_fn::<Option<F>>(),
                callback::once_userdata(callback),
            )
        }
    }

    /// Join a guild voice channel in the Discord desktop client.
    ///
    /// Requires the `CONNECT` permission in the channel. `force` moves the user
    /// even if they are already in another voice channel.
    ///
    /// Completes through [`run_callbacks`](crate::run_callbacks).
    pub fn join_guild_voice_channel<F>(&mut self, channel_id: u64, force: bool, callback: F)
    where
        F: FnOnce(Result<()>) + 'static,
    {
        // SAFETY: the SDK owns the boxed closure and frees it via `free_fn`.
        unsafe {
            sys::Discord_Client_JoinDiscordClientGuildVoiceChannel(
                self.as_raw_mut(),
                channel_id,
                force,
                Some(result_tramp::<F>),
                callback::free_fn::<Option<F>>(),
                callback::once_userdata(callback),
            )
        }
    }

    /// Leave a guild voice channel in the Discord desktop client.
    ///
    /// Completes through [`run_callbacks`](crate::run_callbacks).
    pub fn leave_guild_voice_channel<F>(&mut self, channel_id: u64, callback: F)
    where
        F: FnOnce(Result<()>) + 'static,
    {
        // SAFETY: the SDK owns the boxed closure and frees it via `free_fn`.
        unsafe {
            sys::Discord_Client_LeaveDiscordClientGuildVoiceChannel(
                self.as_raw_mut(),
                channel_id,
                Some(result_tramp::<F>),
                callback::free_fn::<Option<F>>(),
                callback::once_userdata(callback),
            )
        }
    }

    /// Subscribe to events for a guild voice channel.
    ///
    /// Requires full social (communication) access. Events arrive through the
    /// `on_guild_voice_*` handlers.
    ///
    /// Completes through [`run_callbacks`](crate::run_callbacks).
    pub fn subscribe_guild_voice_channel<F>(&mut self, channel_id: u64, callback: F)
    where
        F: FnOnce(Result<()>) + 'static,
    {
        // SAFETY: the SDK owns the boxed closure and frees it via `free_fn`.
        unsafe {
            sys::Discord_Client_SubscribeDiscordClientGuildVoiceChannel(
                self.as_raw_mut(),
                channel_id,
                Some(result_tramp::<F>),
                callback::free_fn::<Option<F>>(),
                callback::once_userdata(callback),
            )
        }
    }

    /// Stop receiving events for a guild voice channel.
    pub fn unsubscribe_guild_voice_channel(&mut self, channel_id: u64) {
        // SAFETY: only requires an initialised handle.
        unsafe { sys::Discord_Client_UnsubscribeDiscordClientGuildVoiceChannel(self.as_raw_mut(), channel_id) }
    }

    /// Be notified when a guild voice channel subscription ends with an error.
    ///
    /// The closure receives the channel ID and the reason.
    pub fn on_guild_voice_channel_error<F>(&mut self, callback: F)
    where
        F: FnMut(u64, crate::Error) + 'static,
    {
        unsafe extern "C" fn tramp<F: FnMut(u64, crate::Error) + 'static>(
            channel_id: u64,
            result: *mut sys::Discord_ClientResult,
            userdata: *mut c_void,
        ) {
            // SAFETY: `userdata` is the boxed `F`; the result is owned by us and
            // released by `to_result`. A successful result carries no error to
            // report, so it is dropped without calling the handler.
            unsafe {
                callback::dispatch_mut::<F>(userdata, |f| {
                    if let Err(e) = to_result(result) {
                        f(channel_id, e)
                    }
                })
            }
        }
        // SAFETY: the SDK owns the boxed closure and frees it via `free_fn`.
        unsafe {
            sys::Discord_Client_SetDiscordClientGuildVoiceChannelErrorCallback(
                self.as_raw_mut(),
                Some(tramp::<F>),
                callback::free_fn::<F>(),
                callback::persistent_userdata(callback),
            )
        }
    }

    fn set_member_callback<F>(&mut self, setter: MemberSetter, callback: F)
    where
        F: FnMut(u64, u64) + 'static,
    {
        // SAFETY: the SDK owns the boxed closure and frees it via `free_fn`.
        unsafe {
            setter(
                self.as_raw_mut(),
                Some(member_tramp::<F>),
                callback::free_fn::<F>(),
                callback::persistent_userdata(callback),
            )
        }
    }

    /// Be notified when a member joins a subscribed guild voice channel.
    ///
    /// The closure receives `(channel_id, user_id)`.
    pub fn on_guild_voice_member_added<F: FnMut(u64, u64) + 'static>(&mut self, callback: F) {
        self.set_member_callback(sys::Discord_Client_SetDiscordClientGuildVoiceMemberAddedCallback, callback)
    }

    /// Be notified when a member leaves a subscribed guild voice channel.
    ///
    /// The closure receives `(channel_id, user_id)`.
    pub fn on_guild_voice_member_removed<F: FnMut(u64, u64) + 'static>(&mut self, callback: F) {
        self.set_member_callback(sys::Discord_Client_SetDiscordClientGuildVoiceMemberRemovedCallback, callback)
    }

    /// Be notified when a member's state (mute, deafen, …) changes in a
    /// subscribed guild voice channel.
    ///
    /// The closure receives `(channel_id, user_id)`.
    pub fn on_guild_voice_member_updated<F: FnMut(u64, u64) + 'static>(&mut self, callback: F) {
        self.set_member_callback(sys::Discord_Client_SetDiscordClientGuildVoiceMemberUpdatedCallback, callback)
    }

    /// Be notified when a member starts speaking in a subscribed guild voice channel.
    ///
    /// The closure receives `(channel_id, user_id)`.
    pub fn on_guild_voice_speaking_started<F: FnMut(u64, u64) + 'static>(&mut self, callback: F) {
        self.set_member_callback(sys::Discord_Client_SetDiscordClientGuildVoiceSpeakingStartedCallback, callback)
    }

    /// Be notified when a member stops speaking in a subscribed guild voice channel.
    ///
    /// The closure receives `(channel_id, user_id)`.
    pub fn on_guild_voice_speaking_stopped<F: FnMut(u64, u64) + 'static>(&mut self, callback: F) {
        self.set_member_callback(sys::Discord_Client_SetDiscordClientGuildVoiceSpeakingStoppedCallback, callback)
    }

    /// Be notified when the user's selected voice channel changes in the Discord
    /// desktop client.
    ///
    /// The closure receives the newly selected channel ID.
    pub fn on_voice_channel_selected<F>(&mut self, callback: F)
    where
        F: FnMut(u64) + 'static,
    {
        unsafe extern "C" fn tramp<F: FnMut(u64) + 'static>(channel_id: u64, userdata: *mut c_void) {
            // SAFETY: `userdata` is the boxed `F` installed below.
            unsafe { callback::dispatch_mut::<F>(userdata, |f| f(channel_id)) }
        }
        // SAFETY: the SDK owns the boxed closure and frees it via `free_fn`.
        unsafe {
            sys::Discord_Client_SetDiscordClientVoiceChannelSelectedCallback(
                self.as_raw_mut(),
                Some(tramp::<F>),
                callback::free_fn::<F>(),
                callback::persistent_userdata(callback),
            )
        }
    }

    /// Be notified when the Discord desktop client's voice connection changes.
    ///
    /// The closure receives the new connection state as Discord reports it.
    pub fn on_voice_connection_status_changed<F>(&mut self, callback: F)
    where
        F: FnMut(String) + 'static,
    {
        unsafe extern "C" fn tramp<F: FnMut(String) + 'static>(
            state: sys::Discord_String,
            userdata: *mut c_void,
        ) {
            // SAFETY: `userdata` is the boxed `F`. The string is owned by us —
            // the C++ wrapper frees it after the callback — so it is taken, inside
            // the guard so an allocation panic cannot unwind across FFI.
            unsafe { callback::dispatch_mut::<F>(userdata, |f| f(string::take(state))) }
        }
        // SAFETY: the SDK owns the boxed closure and frees it via `free_fn`.
        unsafe {
            sys::Discord_Client_SetDiscordClientVoiceConnectionStatusChangedCallback(
                self.as_raw_mut(),
                Some(tramp::<F>),
                callback::free_fn::<F>(),
                callback::persistent_userdata(callback),
            )
        }
    }
}
