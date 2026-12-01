use std::{
    collections::HashMap,
    io::{self, Read, Write},
};

fn main() -> io::Result<()> {
    let mut buf = String::new();
    let mut stdin = io::stdin();
    let mut stdout = io::stdout();
    stdin.read_to_string(&mut buf)?;
    println!("{}", buf);
    // Ok so now we should have the whole input data
    // lets split stuff and parse to numbers
    let ids = buf
        .lines()
        .map(|l| l.parse::<i32>().expect("Not a number passed"));
    // Make an occurence map
    let mut occurence_map: HashMap<i32, i32> = HashMap::new();
    for id in ids {
        match occurence_map.get_mut(&id) {
            Some(existing_count) => {
                *existing_count += 1;
            }
            None => {
                occurence_map.insert(id, 1);
            }
        }
    }
    // Sort it (with biggest values first)
    let mut occurance_list: Vec<(&i32, &i32)> = occurence_map.iter().collect();
    occurance_list.sort_by(|a, b| a.1.cmp(b.1));
    // Take the bottom 3 values and multiply them together
    let bottom_3: Vec<i32> = occurance_list.iter().take(3).map(|e| *e.0).collect();
    let result: i32 = bottom_3.iter().fold(1, |acc, e| acc * e);
    write!(&mut stdout, "{}", result)?;
    Ok(())
}
