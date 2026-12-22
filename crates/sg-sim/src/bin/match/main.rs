//! Whole games without pictures. Owner: lane `match`.
//!
//! `cargo match --level twinbay --seed 1 --minutes 30 --peoples rig,brine --skills even,sharp --games 4 [--brief] [--story] [--times] [--twin]`
//! A skill is `calm`, `even`, `sharp`, or `person`: the scripted one of `sg_sim::player`. Several games run at once, each with the next seed.
//! `--duel "10 rivet" "14 nipper"`: two groups on flat ground; `--learnt 2` with upgrades. `--net [unit ...]`: everybody against everybody of the
//! other peoples for equal cost, as CSV; `--long` one line for each pair. `--prices`: what a unit costs and stands for.
//! Fails when `sg_sim::check` finds something BROKEN.

#![forbid(unsafe_code)]

mod args;
mod duels;
mod game;
mod story;

use args::Args;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args = Args::new();
    let rules = sg_rules::rules();
    if args.flag("--help") {
        println!("--level --seed --minutes --peoples a,b --skills a,b --games n --threads n --brief --story --times --twin");
        println!("--duel \"10 rivet\" \"14 nipper\" [--learnt n] [--story] | --net [unit ...] [--long] [--learnt n] | --prices | --levels");
        return ExitCode::SUCCESS;
    }
    if args.flag("--levels") {
        for l in sg_maps::levels() {
            println!("{:12} {} players  {}", l.key, l.seats, l.name[0]);
        }
        return ExitCode::SUCCESS;
    }
    let done = if args.flag("--duel") {
        duels::duel(&rules, &args)
    } else if args.flag("--net") {
        duels::net(&rules, &args)
    } else if args.flag("--prices") {
        duels::prices(&rules);
        Ok(true)
    } else {
        game::games(&rules, &args)
    };
    match done {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(why) => {
            eprintln!("{why}");
            ExitCode::from(2)
        }
    }
}
