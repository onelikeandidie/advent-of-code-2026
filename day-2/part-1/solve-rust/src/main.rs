use std::io::{self, Read, Write};

const MAP: &str = "roygbv";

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
    let program = Program(instructions);
    let mut robot: Robot = Robot { index: 0, usage: 0 };
    robot.run_program(&map, &program);
    write!(stdout, "{}", robot.usage)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROGRAM_1: &str = "roygbv";
    const PROGRAM_2: &str = "vbgyor";
    const PROGRAM_3: &str = "vvvvvv";
    const PROGRAM_4: &str = "obbvb";

    #[test]
    fn run_program_1() {
        let expected_usage = 11;
        let tiles: Vec<Tile> = MAP.to_string().chars().collect();
        let map = TileMap(tiles);
        let instructions: Vec<Tile> = PROGRAM_1.to_string().chars().collect();
        let program = Program(instructions);
        let mut robot: Robot = Robot { index: 0, usage: 0 };
        robot.run_program(&map, &program);
        assert_eq!(robot.usage, expected_usage);
    }

    #[test]
    fn run_program_2() {
        let expected_usage = 30;
        let tiles: Vec<Tile> = MAP.to_string().chars().collect();
        let map = TileMap(tiles);
        let instructions: Vec<Tile> = PROGRAM_2.to_string().chars().collect();
        let program = Program(instructions);
        let mut robot: Robot = Robot { index: 0, usage: 0 };
        robot.run_program(&map, &program);
        assert_eq!(robot.usage, expected_usage);
    }

    #[test]
    fn run_program_3() {
        let expected_usage = 35;
        let tiles: Vec<Tile> = MAP.to_string().chars().collect();
        let map = TileMap(tiles);
        let instructions: Vec<Tile> = PROGRAM_3.to_string().chars().collect();
        let program = Program(instructions);
        let mut robot: Robot = Robot { index: 0, usage: 0 };
        robot.run_program(&map, &program);
        assert_eq!(robot.usage, expected_usage);
    }

    #[test]
    fn run_program_4() {
        let expected_usage = 16;
        let tiles: Vec<Tile> = MAP.to_string().chars().collect();
        let map = TileMap(tiles);
        let instructions: Vec<Tile> = PROGRAM_4.to_string().chars().collect();
        let program = Program(instructions);
        let mut robot: Robot = Robot { index: 0, usage: 0 };
        robot.run_program(&map, &program);
        assert_eq!(robot.usage, expected_usage);
    }
}
