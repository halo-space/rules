use std::num::NonZeroUsize;

mod cancel;
mod repeat;
mod switch;

fn rounds() -> usize {
    std::env::var_os("FLOW_SOAK_ROUNDS").map_or(1_024, |value| {
        value
            .to_str()
            .expect("FLOW_SOAK_ROUNDS must be UTF-8")
            .parse::<NonZeroUsize>()
            .expect("FLOW_SOAK_ROUNDS must be a positive integer")
            .get()
    })
}
