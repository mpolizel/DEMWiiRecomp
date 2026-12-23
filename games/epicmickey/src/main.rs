//! Disney Epic Mickey (SEME4Q) on the engine. Its addresses were found by comparing its code with
//! Donkey Kong Country Returns's (tools/find-like.py): its OS, KPAD and WPAD are the same.

use sb4_host::{Code, Port};
use sb4_hw::GuestOs;

// The two addresses of game.cfg: the hooks os_save_context and os_init_context.
sb4_host::os_hooks!(save_context: orig_fn_8059ab70, init_context: orig_fn_8059ad70);

// The Wii Remotes: Galaxy 2's KPAD (channels of 1672 bytes, records of 240).
sb4_host::pad_hooks!(probe: orig_fn_805db800, get_info_async: orig_fn_805dbb80, control_motor: orig_fn_805dbda0);

static PADS: sb4_host::pad::PadLibrary = sb4_host::pad::PadLibrary {
    kpad_channel0: 0x8079_a988,
    kpad_channel_size: 1672,
    connect_callback: sb4_host::pad::Callback::Kpad(0x63C),
    repeat: 0x5EC,
    status_size: 0xF0,
    wpad_blocks: 0x8079_47d0,
    extension_callback: 0x8E4,
    motor_enabled: Some(0x806f_da38),
    remote_idle: Some(0x806f_d5cc),
    nunchuk: true,
    speaker: None,
    wheel: false,
};

struct Game;

impl Port for Game {
    fn title(&self) -> &str {
        "Disney Epic Mickey"
    }

    fn code(&self) -> Code {
        Code {
            game_id: sb4_code::GAME_ID,
            entry_point: sb4_code::ENTRY_POINT,
            functions: &sb4_code::FUNCTIONS,
            code: &sb4_code::CODE,
            noreturn: &sb4_code::NORETURN,
            idle: &sb4_code::IDLE,
            modules: &sb4_code::MODULE_TEXT,
            pokes: &sb4_code::MODULE_POKES,
            intro: &sb4_code::INTRO,
        }
    }

    fn guest_os(&self) -> GuestOs {
        // __OSDispatchInterrupt and the decrementer's callback.
        GuestOs { dispatch_interrupt: 0x8059_edb0, decrementer_callback: 0x8059_9740 }
    }

    fn commit(&self) -> Option<&'static str> {
        None
    }

    fn loads_modules(&self) -> bool {
        true
    }

    fn pads(&self) -> Option<&'static sb4_host::pad::PadLibrary> {
        Some(&PADS)
    }
}

fn main() -> std::process::ExitCode {
    sb4_host::run(&Game)
}
