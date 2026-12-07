#![cfg_attr(target_os = "none", no_std)]

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
mod web;

use watchrs_watch_api::Watch;

pub async fn main(watch: &mut impl Watch) -> ! {
    loop {
        watch.set_backlight(true);
        watch.delay_ms(200).await;
        watch.set_backlight(false);
        watch.delay_ms(800).await;
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use core::{
        cell::RefCell,
        future::poll_fn,
        pin::pin,
        task::{Context, Poll, Waker},
    };
    use std::vec::Vec;

    use super::*;

    #[derive(Debug, PartialEq, Eq)]
    enum Event {
        Backlight(bool),
        Wait(u32),
    }

    struct FakeWatch<'a>(&'a RefCell<Vec<Event>>);

    impl Watch for FakeWatch<'_> {
        fn set_backlight(&mut self, on: bool) {
            self.0.borrow_mut().push(Event::Backlight(on));
        }

        async fn delay_ms(&mut self, ms: u32) {
            self.0.borrow_mut().push(Event::Wait(ms));
            let mut waiting = true;
            poll_fn(|cx| {
                if core::mem::take(&mut waiting) {
                    cx.waker().wake_by_ref();
                    Poll::Pending
                } else {
                    Poll::Ready(())
                }
            })
            .await;
        }
    }

    #[test]
    fn app_writes_one_led_state_per_wait_and_repeats() {
        let events = RefCell::new(Vec::new());
        let mut watch = FakeWatch(&events);
        let mut app = pin!(main(&mut watch));
        let mut cx = Context::from_waker(Waker::noop());

        for (on, ms) in [(true, 200), (false, 800), (true, 200), (false, 800)] {
            assert!(app.as_mut().poll(&mut cx).is_pending());
            assert_eq!(*events.borrow(), [Event::Backlight(on), Event::Wait(ms)]);
            events.borrow_mut().clear();
        }
    }
}
