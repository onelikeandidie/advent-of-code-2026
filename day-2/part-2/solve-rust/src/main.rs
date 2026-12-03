use std::io::{self, Read, Write};

const MAP: &str = "roygbv";
const POSSIBLE_INSTRUCTIONS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

type Tile = char;

#[derive(Debug)]
struct TileMap(Vec<Tile>);

impl TileMap {
    fn get_at(&self, index: usize) -> Tile {
        let offset = index % self.0.len();
        return self
            .0
            .get(offset)
            .expect("Somehow this was out of the map")
            .to_owned();
    }

    fn find_next(&self, target: &Tile, after: usize) -> usize {
        let clamped_after = after % self.0.len();
        let result = self.0.iter().skip(clamped_after).position(|t| t == target);
        println!("{:?}", result);
        return match result {
            Some(index) => index,
            None => (self.0.len() - clamped_after) + self.find_next(target, 0),
        } + after;
    }
}

struct Robot {
    index: i32,
    usage: i32,
}

impl Robot {
    fn step(&mut self) {
        self.index += 1;
        self.usage += 1;
    }

    fn walk(&mut self, map: &TileMap, target: &Tile) -> i32 {
        let next_index = map.find_next(target, (self.index) as usize);
        let distance = next_index as i32 - self.index;
        self.index += distance;
        self.usage += distance;
        return distance;
    }

    fn get_current(&mut self, map: &TileMap) -> Tile {
        return map.get_at(self.index as usize);
    }

    fn run_program(&mut self, map: &TileMap, program: &Program) {
        let mut i: usize = 0;
        println!("{:?}", map);
        println!("{:?}", program);
        loop {
            let target = program.0.get(i);
            if target.is_none() {
                break;
            };
            let target = target.unwrap();
            if self.get_current(map) == target.clone() {
                println!("Stepped forward, consuming: 1 unit of fuel");
                self.step();
            }
            let fuel_consumed = self.walk(map, target);
            println!(
                "Traveled to: {}, consumed: {} units of fuel",
                target, fuel_consumed
            );
            i += 1
        }
    }
}

#[derive(Debug)]
struct Program(Vec<Tile>);

impl Program {
    /**
    This function will agregate the instructions so that the robot travels a
    longer distance for this map.
    */
    fn optimize_program(&self, map: &TileMap) -> Program {
        let mut new_instructions: Vec<Tile> = Vec::new();
        let mut available_instructions: Vec<Tile> = POSSIBLE_INSTRUCTIONS
            .iter()
            .filter(|&i| self.0.contains(i))
            .map(|&i| i.clone())
            .collect();
        let mut pos: usize = 0;
        for _ in 0..self.0.len() {
            let current = map.get_at(pos);
            // println!("Currently at: {} ({})", current, pos);
            let mut furthest: (Tile, usize, i32) = ('.', 0, -1);
            for (index, instruction) in &available_instructions
                .iter()
                .enumerate()
                .collect::<Vec<(usize, &Tile)>>()
            {
                let i = **instruction;
                let offset = if current == i { 1 } else { 0 };
                let next = map.find_next(&instruction, pos + offset);
                // println!("Next {}: {} -> {}", i, pos, next);
                let distance = next - pos;
                if furthest.1 < distance {
                    // println!("New furthest: {} ({})", i, distance);
                    furthest = (i, distance, *index as i32);
                }
            }
            pos += furthest.1;
            // furthest away should be found by now
            if furthest.0 != '.' && furthest.2 >= 0 {
                let mut repeats: Vec<Tile> = self
                    .0
                    .iter()
                    .filter(|&i| i == &furthest.0)
                    .map(|&i| i.clone())
                    .collect();
                new_instructions.append(&mut repeats);
                available_instructions.remove(furthest.2 as usize);
            }
        }
        // new_instructions.reverse();
        return Program(new_instructions);
    }
}

/**

I actually like this solution. Makes it's a little OOP but I like the
re-use-ability.

Basically, a robot will execute a program over a map of waypoints. Finds the
distance to the next waypoint and adds that to the fuel usage. If the current
position is the same one as the next instruction, it will step over that and
only then will run that instruction.

*/
fn main() -> io::Result<()> {
    let mut buf = String::new();
    let mut stdin = io::stdin();
    let mut stdout = io::stdout();
    stdin.read_to_string(&mut buf)?;

    let tiles: Vec<Tile> = MAP.to_string().chars().collect();
    let map = TileMap(tiles);
    let instructions: Vec<Tile> = buf.trim().chars().collect();
    let program = Program(instructions).optimize_program(&map);
    let mut robot: Robot = Robot { index: 0, usage: 0 };
    robot.run_program(&map, &program);
    write!(stdout, "{}", robot.usage)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROGRAM_1: &str = "rybryb";
    const PROGRAM_2: &str = "vrvbvg";
    const PROGRAM_3: &str = "groovyyoyo";
    const PROGRAM_4: &str = "roygbvroygbvroygbv";

    #[test]
    fn run_program_1() {
        let expected_usage = 32;
        let tiles: Vec<Tile> = MAP.to_string().chars().collect();
        let map = TileMap(tiles);
        let instructions: Vec<Tile> = PROGRAM_1.to_string().chars().collect();
        let program = Program(instructions).optimize_program(&map);
        let mut robot: Robot = Robot { index: 0, usage: 0 };
        robot.run_program(&map, &program);
        assert_eq!(robot.usage, expected_usage);
    }

    #[test]
    fn run_program_2() {
        let expected_usage = 33;
        let tiles: Vec<Tile> = MAP.to_string().chars().collect();
        let map = TileMap(tiles);
        let instructions: Vec<Tile> = PROGRAM_2.to_string().chars().collect();
        let program = Program(instructions).optimize_program(&map);
        let mut robot: Robot = Robot { index: 0, usage: 0 };
        robot.run_program(&map, &program);
        assert_eq!(robot.usage, expected_usage);
    }

    #[test]
    fn run_program_3() {
        let expected_usage = 55;
        let tiles: Vec<Tile> = MAP.to_string().chars().collect();
        let map = TileMap(tiles);
        let instructions: Vec<Tile> = PROGRAM_3.to_string().chars().collect();
        let program = Program(instructions).optimize_program(&map);
        let mut robot: Robot = Robot { index: 0, usage: 0 };
        robot.run_program(&map, &program);
        assert_eq!(robot.usage, expected_usage);
    }

    #[test]
    fn run_program_4() {
        let expected_usage = 103;
        let tiles: Vec<Tile> = MAP.to_string().chars().collect();
        let map = TileMap(tiles);
        let instructions: Vec<Tile> = PROGRAM_4.to_string().chars().collect();
        let program = Program(instructions).optimize_program(&map);
        let mut robot: Robot = Robot { index: 0, usage: 0 };
        robot.run_program(&map, &program);
        assert_eq!(robot.usage, expected_usage);
    }
}
