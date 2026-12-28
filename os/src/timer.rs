use riscv::register::time;
use crate::config::CLOCK_FREQ;
use crate::sbi::set_timer;
use core::sync::atomic::{AtomicUsize, Ordering};
use crate::config::MAX_APP_NUM;

static INTERRUPTS: [AtomicUsize; MAX_APP_NUM] =
    [const { AtomicUsize::new(0) }; MAX_APP_NUM];

const TICKS_PER_SEC: usize = 100;
const MSEC_PER_SEC: usize = 1000;

pub fn get_time() -> usize {
    time::read()
}

pub fn get_time_ms() -> usize {
    get_time() / (CLOCK_FREQ / MSEC_PER_SEC)
}

pub fn set_next_trigger() {
    set_timer(get_time() + CLOCK_FREQ / TICKS_PER_SEC);
}

pub fn record_interrupt(task_id: usize) {
    if let Some(count) = INTERRUPTS.get(task_id) { count.fetch_add(1, Ordering::Relaxed); }
}

#[allow(dead_code)]
pub fn print_statistics(num_app: usize) {
    for (id, count) in INTERRUPTS.iter().enumerate().take(num_app) {
        println!("[timer] task {} interrupts = {}", id, count.load(Ordering::Relaxed));
    }
}
