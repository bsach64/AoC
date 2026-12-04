use std::{collections::HashMap, fs::read_to_string, vec};

fn main() {
    let mut numbers: Vec<i64> = vec![];

    read_to_string("input.txt")
        .expect("input not found")
        .split("\n")
        .for_each(|x| 
            if !x.is_empty() {
                numbers.push(x.parse::<i64>().unwrap())
            }
        );

    let mut buckets: Vec<Vec<i64>> = vec![vec![]; numbers.len()];
    let mut freq: HashMap<i64, u64> = HashMap::new();

    for num in numbers {
        freq.entry(num).and_modify(|cnt| *cnt += 1).or_insert(1);
    }

    for (num, cnt) in freq {
        buckets[cnt as usize].push(num);
    }

    let mut top_3: Vec<i64> = vec![];

    for bucket in buckets {
        for n in bucket {
            if top_3.len() >= 3 {
                break;
            }
            top_3.push(n);
        }
    }

    println!("{:?}", top_3.iter().fold(1, |acc, x| acc * x));
}
