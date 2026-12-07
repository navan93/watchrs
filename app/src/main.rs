#![cfg_attr(all(target_arch = "arm", target_os = "none"), no_std, no_main)]

#[cfg(all(target_arch = "arm", target_os = "none"))]
#[cortex_m_rt::entry]
fn boot() -> ! {
    use core::{
        pin::pin,
        task::{Context, Poll, Waker},
    };
    use panic_halt as _;

    let mut watch = watchrs_firmware::GreenBoard::take().expect("board already initialized");
    let mut app = pin!(watchrs_app::main(&mut watch));

    // This HAL waits synchronously, so the app never yields on the board.
    match app.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(never) => never,
        Poll::Pending => panic!("blocking watch HAL yielded"),
    }
}

#[cfg(not(all(target_arch = "arm", target_os = "none")))]
fn main() {
    eprintln!("Use `cargo firmware` for the watch or see the browser build in README.md.");
}
