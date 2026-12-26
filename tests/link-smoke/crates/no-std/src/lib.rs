#![no_std]

#[cfg(target_family = "windows")]
use oldwin_targets as _;

#[cfg(not(test))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
