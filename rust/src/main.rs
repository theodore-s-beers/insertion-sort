#![warn(clippy::pedantic)]
#![allow(clippy::uninlined_format_args)]

use std::time::Instant;

fn main() {
    let mut big_vec = vec![0i32; 10_000];
    rand::fill(&mut big_vec);

    // println!("{:?}", big_array);
    let mut cloned = big_vec.clone();

    let start = Instant::now();
    insertion_sort(&mut big_vec);
    let duration = start.elapsed();

    println!("Sorting time for 10,000 integers: {:?}", duration);
    // println!("{:?}", big_array);

    cloned.sort_unstable();
    assert_eq!(big_vec, cloned);
    println!("Sorted correctly!");
}

fn insertion_sort(arr: &mut [i32]) {
    for i in 1..arr.len() {
        let mut j = i;

        while j > 0 && arr[j] < arr[j - 1] {
            arr.swap(j, j - 1);
            j -= 1;
        }
    }
}
