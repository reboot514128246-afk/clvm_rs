use clvmr::allocator::Allocator;
use clvmr::chia_dialect::ClvmFlags;
use clvmr::more_ops::op_div;
use clvmr::reduction::Reduction;
use std::time::Instant;

fn test_div(a: &mut Allocator, size1: usize, size2: usize) -> (u64, f64) {
    let mut b1 = vec![0u8; size1];
    if !b1.is_empty() { b1[0] = 0x40; }
    let mut b2 = vec![0u8; size2];
    if !b2.is_empty() { b2[0] = 0x40; }

    let n1 = a.new_atom(&b1).unwrap();
    let n2 = a.new_atom(&b2).unwrap();
    let arg2 = a.new_pair(n2, a.nil()).unwrap();
    let input = a.new_pair(n1, arg2).unwrap();

    let start = Instant::now();
    let res = op_div(a, input, 1_000_000_000_000, ClvmFlags::empty());
    let duration = start.elapsed();

    if let Ok(Reduction(cost, _)) = res {
        let ns_per_unit = duration.as_nanos() as f64 / cost as f64;
        println!("Size: {:7} / {:7} bytes, Time: {:12?}, Cost: {:9}, ns/unit: {:8.2}",
            size1, size2, duration, cost, ns_per_unit);
        (cost, ns_per_unit)
    } else {
        panic!("Error: {:?}", res.unwrap_err());
    }
}

fn main() {
    let mut a = Allocator::new();
    println!("Testing op_div complexity (quadratic mismatch):");
    let sizes = [100_000, 200_000, 400_000, 800_000, 1_600_000];
    let mut last_ns_per_unit = 0.0;
    for &s in &sizes {
        let (_, ns_per_unit) = test_div(&mut a, s, s / 2);
        if last_ns_per_unit > 0.0 {
            println!("   Complexity scaling factor: {:.2}x (expected ~2x for quadratic)", ns_per_unit / last_ns_per_unit);
        }
        last_ns_per_unit = ns_per_unit;
    }

    // Extrapolate to 11 billion cost
    let max_block_cost: u64 = 11_000_000_000;
    // Use the ns/unit from the largest test case
    let final_ns_per_unit = last_ns_per_unit;
    let estimated_total_ns = final_ns_per_unit * max_block_cost as f64;
    let estimated_total_secs = estimated_total_ns / 1_000_000_000.0;

    println!("\nExtrapolation to 11 billion cost limit:");
    println!("Using ns/unit from 1.6MB/0.8MB case: {:.2} ns", final_ns_per_unit);
    println!("Estimated time to exhaust block cost: {:.2} seconds ({:.2} hours)",
        estimated_total_secs, estimated_total_secs / 3600.0);
    println!("NOTE: Since the complexity is quadratic, larger operands would yield even worse results within the same cost limit.");
}
