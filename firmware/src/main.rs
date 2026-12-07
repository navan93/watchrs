#![no_std]
#![no_main]

mod bsp;

#[cortex_m_rt::entry]
fn main() -> ! {
    use core::{
        pin::pin,
        task::{Context, Poll, Waker},
    };
    use panic_halt as _;

    let mut watch = bsp::GreenBoard::take().expect("board already initialized");
    let mut app = pin!(watchrs_app::app_main(&mut watch));
    let mut cx = Context::from_waker(Waker::noop());

    // The current board delay blocks, so the app never suspends on hardware.
    match app.as_mut().poll(&mut cx) {
        Poll::Ready(never) => never,
        Poll::Pending => panic!("blocking watch HAL yielded"),
    }
}
