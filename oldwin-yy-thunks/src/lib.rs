#![no_std]

#[cfg(all(
    target_arch = "x86_64",
    target_env = "msvc",
    feature = "oldwin-platform-yy-thunks-x86_64-vista"
))]
use oldwin_platform_yy_thunks_x86_64_vista as _;
#[cfg(all(
    target_arch = "x86_64",
    target_env = "msvc",
    feature = "oldwin-platform-yy-thunks-x86_64-win7"
))]
use oldwin_platform_yy_thunks_x86_64_win7 as _;
#[cfg(all(
    target_arch = "x86_64",
    target_env = "msvc",
    feature = "oldwin-platform-yy-thunks-x86_64-win8"
))]
use oldwin_platform_yy_thunks_x86_64_win8 as _;
#[cfg(all(
    target_arch = "x86_64",
    target_env = "msvc",
    feature = "oldwin-platform-yy-thunks-x86_64-win10"
))]
use oldwin_platform_yy_thunks_x86_64_win10 as _;
#[cfg(all(
    target_arch = "x86_64",
    target_env = "msvc",
    feature = "oldwin-platform-yy-thunks-x86_64-xp"
))]
use oldwin_platform_yy_thunks_x86_64_xp as _;
#[cfg(all(
    target_arch = "x86",
    target_env = "msvc",
    feature = "oldwin-platform-yy-thunks-x86-vista"
))]
use oldwin_platform_yy_thunks_x86_vista as _;
#[cfg(all(
    target_arch = "x86",
    target_env = "msvc",
    feature = "oldwin-platform-yy-thunks-x86-win7"
))]
use oldwin_platform_yy_thunks_x86_win7 as _;
#[cfg(all(
    target_arch = "x86",
    target_env = "msvc",
    feature = "oldwin-platform-yy-thunks-x86-win8"
))]
use oldwin_platform_yy_thunks_x86_win8 as _;
#[cfg(all(
    target_arch = "x86",
    target_env = "msvc",
    feature = "oldwin-platform-yy-thunks-x86-win10"
))]
use oldwin_platform_yy_thunks_x86_win10 as _;
#[cfg(all(
    target_arch = "x86",
    target_env = "msvc",
    feature = "oldwin-platform-yy-thunks-x86-xp"
))]
use oldwin_platform_yy_thunks_x86_xp as _;
