#![no_std]

#[cfg(all(
    target_arch = "x86_64",
    target_env = "msvc",
    feature = "oldwin-platform-vc-ltl5-x86_64-vista"
))]
use oldwin_platform_vc_ltl5_x86_64_vista as _;
#[cfg(all(
    target_arch = "x86_64",
    target_env = "msvc",
    feature = "oldwin-platform-vc-ltl5-x86_64-win7"
))]
use oldwin_platform_vc_ltl5_x86_64_win7 as _;
#[cfg(all(
    target_arch = "x86_64",
    target_env = "msvc",
    feature = "oldwin-platform-vc-ltl5-x86_64-win8"
))]
use oldwin_platform_vc_ltl5_x86_64_win8 as _;
#[cfg(all(
    target_arch = "x86_64",
    target_env = "msvc",
    feature = "oldwin-platform-vc-ltl5-x86_64-win10"
))]
use oldwin_platform_vc_ltl5_x86_64_win10 as _;
#[cfg(all(
    target_arch = "x86_64",
    target_env = "msvc",
    feature = "oldwin-platform-vc-ltl5-x86_64-xp-part1"
))]
use oldwin_platform_vc_ltl5_x86_64_xp_part1 as _;
#[cfg(all(
    target_arch = "x86_64",
    target_env = "msvc",
    feature = "oldwin-platform-vc-ltl5-x86_64-xp-part2"
))]
use oldwin_platform_vc_ltl5_x86_64_xp_part2 as _;
#[cfg(all(
    target_arch = "x86",
    target_env = "msvc",
    feature = "oldwin-platform-vc-ltl5-x86-vista"
))]
use oldwin_platform_vc_ltl5_x86_vista as _;
#[cfg(all(
    target_arch = "x86",
    target_env = "msvc",
    feature = "oldwin-platform-vc-ltl5-x86-win7"
))]
use oldwin_platform_vc_ltl5_x86_win7 as _;
#[cfg(all(
    target_arch = "x86",
    target_env = "msvc",
    feature = "oldwin-platform-vc-ltl5-x86-win8"
))]
use oldwin_platform_vc_ltl5_x86_win8 as _;
#[cfg(all(
    target_arch = "x86",
    target_env = "msvc",
    feature = "oldwin-platform-vc-ltl5-x86-win10"
))]
use oldwin_platform_vc_ltl5_x86_win10 as _;
#[cfg(all(
    target_arch = "x86",
    target_env = "msvc",
    feature = "oldwin-platform-vc-ltl5-x86-xp-part1"
))]
use oldwin_platform_vc_ltl5_x86_xp_part1 as _;
#[cfg(all(
    target_arch = "x86",
    target_env = "msvc",
    feature = "oldwin-platform-vc-ltl5-x86-xp-part2"
))]
use oldwin_platform_vc_ltl5_x86_xp_part2 as _;
