use randomizer_utilities::dmc::versions::{Game, VersionInformation};
use randomizer_utilities::get_base_address;
use std::thread;
use std::time::Duration;

pub(crate) fn wait_for_init(info: VersionInformation) {
    log::debug!("Waiting for init");
    let (offset, pattern) = match info.game_type {
        Game::DMC1 => (0x2C3B30, &[0x48, 0x89, 0x5C, 0x24]),
        Game::DMC2 => (0x1CDE50, &[0x85, 0xC9, 0x74, 0x40]),
        Game::DMC3 => (0x1B45A0, &[0x44, 0x0F, 0xB6, 0x49]),
        Game::DMCLauncher | Game::Unknown => {
            log::info!("Unknown game or DMC Launcher. Will not wait for decryption");
            return;
        }
    };

    thread::spawn(move || {
        loop {
            unsafe {
                // Check 4 bytes from addr
                if std::slice::from_raw_parts(
                    (get_base_address(info.game_type.get_file_name()) + offset) as *const u8,
                    4,
                ) == pattern
                {
                    log::debug!("Game is ready");
                    crate::load_relevant_files(info);
                    break;
                }
            }
            // No need to check every cycle
            thread::sleep(Duration::from_millis(10));
        }

        log::debug!("Thread exiting");
    });
}
