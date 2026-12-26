use std::alloc::{GlobalAlloc, Layout, System as Alloc};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
struct Counter;
static COUNT: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        COUNT.fetch_add(1, Relaxed);
        BYTES.fetch_add(l.size(), Relaxed);
        unsafe { Alloc.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { Alloc.dealloc(p, l) }
    }
}
#[global_allocator]
static ALLOC: Counter = Counter;
use ode_solvers::{DVector, Dop853, Dopri5, OutputType, System};
struct Decay;
impl System<f64, DVector<f64>> for Decay {
    fn system(&self, _: f64, y: &DVector<f64>, dy: &mut DVector<f64>) {
        for (a, b) in dy.iter_mut().zip(y.iter()) {
            *a = -*b;
        }
    }
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let n: usize = args[1].parse().unwrap();
    let freq: u32 = args[2].parse().unwrap();
    let it = 1;
    COUNT.store(0, Relaxed);
    BYTES.store(0, Relaxed);
    let mut checksum = 0.;
    for _ in 0..it {
        let y = DVector::from_fn(n, |i, _| 1. + (i % 13) as f64);
        macro_rules! solve {
            ($s:ident) => {{
                let mut step = $s::from_param(
                    Decay,
                    0.,
                    1.,
                    0.01,
                    y,
                    1e-7,
                    1e-9,
                    0.9,
                    0.04,
                    0.2,
                    10.,
                    0.01,
                    0.01,
                    10000,
                    freq,
                    OutputType::Sparse,
                );
                let stats = step.integrate().unwrap();
                assert!(stats.accepted_steps >= 99);
                checksum += step.y_out().last().unwrap().sum();
            }};
        }
        if args[3] == "5" {
            solve!(Dopri5)
        } else {
            solve!(Dop853)
        }
    }
    println!(
        "{} {} {}",
        COUNT.load(Relaxed),
        BYTES.load(Relaxed),
        checksum.to_bits()
    );
}
