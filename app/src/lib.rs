#![no_std]

use watchrs_watch_api::Watch;

pub async fn run(watch: &mut impl Watch) -> ! {
    loop {
        watch.set_backlight(true);
        watch.delay_ms(200).await;
        watch.set_backlight(false);
        watch.delay_ms(800).await;
    }
}
