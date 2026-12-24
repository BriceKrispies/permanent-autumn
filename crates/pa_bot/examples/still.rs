//! Where a recorded run stood still although it wanted to walk: `cargo run --release -p pa_bot --example still tape...`

use pa_bot::tape::{Tape, advance, start};

fn main() -> anyhow::Result<()> {
    for path in std::env::args().skip(1) {
        let tape = Tape::load(path.as_ref())?;
        let mut sim = start(tape.config.clone());
        let (mut since, mut at, mut asked) = (0u64, sim.state.player.pos, 0u32);
        println!("{path}: {} s", tape.ticks / 60);
        for (n, i) in &tape.inputs {
            for _ in 0..*n {
                advance(&mut sim, i);
                let p = &sim.state.player;
                asked += u32::from(i.move_axis != glam::Vec2::ZERO);
                let t = sim.state.tick;
                if p.pos.distance(at) > 0.4 {
                    if t - since > 120 {
                        println!(
                            "  {:.1}-{:.1} s at {:.1}, asked to walk {asked} ticks",
                            since as f32 / 60.0,
                            t as f32 / 60.0,
                            at
                        );
                    }
                    (since, at, asked) = (t, p.pos, 0);
                }
            }
        }
        let p = &sim.state.player;
        let t = sim.state.tick;
        let nav = &sim.level().nav;
        println!("  open ground under it: {:?}", pa_world::nav::nearest_walkable(nav, p.pos, 0.01));
        println!("  nearest open ground: {:?}", pa_world::nav::nearest_walkable(nav, p.pos, 4.0));
        println!(
            "  end: still for {:.1} s at {:.2}, asked {asked} ticks, input {:?}, grounded {}, velocity {}",
            (t - since) as f32 / 60.0, p.pos, tape.inputs.last(), p.grounded, p.vel
        );
    }
    Ok(())
}
