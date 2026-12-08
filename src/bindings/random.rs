use macroquad::rand::{gen_range, rand, srand};
use steel::rvals::{Result, SteelVal};
use steel::steel_vm::builtin::BuiltInModule;
use steel::steel_vm::register_fn::RegisterFn;
use steel::stop;

use crate::types::{sequence_elements, steel_to_f32, steel_to_i64};

pub fn register(module: &mut BuiltInModule) {
    module
        .register_fn("rand-seed!", |seed: SteelVal| -> Result<()> {
            let s = steel_to_i64(&seed)? as u64;
            srand(s);
            Ok(())
        })
        .register_fn("rand-f32", || -> f64 {
            gen_range(0.0_f32, 1.0_f32) as f64
        })
        .register_fn(
            "rand-range",
            |min: SteelVal, max: SteelVal| -> Result<f64> {
                let lo = steel_to_f32(&min)?;
                let hi = steel_to_f32(&max)?;
                if lo >= hi {
                    return Ok(lo as f64);
                }
                Ok(gen_range(lo, hi) as f64)
            },
        )
        .register_fn("rand-int", |min: SteelVal, max: SteelVal| -> Result<isize> {
            let lo = steel_to_i64(&min)?;
            let hi = steel_to_i64(&max)?;
            if lo >= hi {
                return Ok(lo as isize);
            }
            let span = (hi - lo) as u64;
            let val = lo + (rand() as u64 % span) as i64;
            Ok(val as isize)
        })
        .register_fn("rand-bool", |prob: SteelVal| -> Result<bool> {
            let p = steel_to_f32(&prob)?.clamp(0.0, 1.0);
            Ok(gen_range(0.0_f32, 1.0_f32) < p)
        })
        .register_fn("rand-choose", |seq: SteelVal| -> Result<SteelVal> {
            let elems = sequence_elements(&seq).ok_or_else(|| {
                steel::SteelErr::new(
                    steel::rerrs::ErrorKind::TypeMismatch,
                    format!("rand-choose: expected list or vector, found: {seq}"),
                )
            })?;
            if elems.is_empty() {
                stop!(Generic => "rand-choose: cannot choose from an empty sequence");
            }
            let idx = (rand() as usize) % elems.len();
            Ok(elems[idx].clone())
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use steel::steel_vm::engine::Engine;

    #[test]
    fn test_random_seeded_determinism_and_ranges() {
        let mut vm = Engine::new();
        let mut m = BuiltInModule::new("macroquad");
        register(&mut m);
        vm.register_module(m);
        vm.run("(require-builtin macroquad)").unwrap();

        let r1 = vm
            .run(
                r#"
                (rand-seed! 12345)
                (list (rand-f32) (rand-range 10 20) (rand-int 0 100) (rand-choose '(a b c)))
                "#,
            )
            .unwrap();
        let r2 = vm
            .run(
                r#"
                (rand-seed! 12345)
                (list (rand-f32) (rand-range 10 20) (rand-int 0 100) (rand-choose '(a b c)))
                "#,
            )
            .unwrap();
        assert_eq!(r1.last(), r2.last());
    }
}
