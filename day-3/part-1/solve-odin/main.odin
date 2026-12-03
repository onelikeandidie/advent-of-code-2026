package main

import "core:fmt"
import "core:os"
import "core:strings"

Vector2 :: struct {
	x: u32,
	y: u32,
}

new_vec2 :: proc(x: u32, y: u32) -> Vector2 {
	return Vector2{x = x, y = y}
}

Tile :: enum {
	Ground,
	Tree,
	Unknown,
}

tile_from_rune :: proc(r: rune) -> Tile {
	switch r {
	case '.':
		return Tile.Ground
	case '#':
		return Tile.Tree
	}
	return Tile.Unknown
}

rune_from_tile :: proc(t: Tile) -> rune {
	switch t {
	case .Ground:
		return '.'
	case .Tree:
		return '#'
	case .Unknown:
		return 'U'
	}
	return ' '
}

TileMap :: struct {
	width:  u32,
	height: u32,
	tiles:  [32768]Tile,
}

import_map :: proc(raw_map: string) -> TileMap {
	lines := strings.split_lines(raw_map)
	// length of first line decides width of map
	width := cast(u32)len(lines[0])
	height := cast(u32)len(lines)
	delete(lines)
	tiles: [32768]Tile = {}
	i := 0
	for r in raw_map {
		tile := tile_from_rune(r)
		if tile == .Unknown {
			continue
		}
		tiles[i] = tile
		i += 1
	}
	return TileMap{width = width, height = height, tiles = tiles}
}

tile_map_to_string :: proc(tile_map: TileMap) -> string {
	buf := strings.builder_make_len(cast(int)(tile_map.height * tile_map.width))
	for y in 0 ..< tile_map.height {
		line := strings.builder_make_len(cast(int)(tile_map.width))
		for x in 0 ..< tile_map.width {
			offset := y * tile_map.width
			tile := tile_map.tiles[offset + x]
			strings.write_rune(&line, rune_from_tile(tile))
		}
		strings.write_string(&buf, strings.to_string(line))
		strings.write_rune(&buf, '\n')
		strings.builder_destroy(&line)
	}
	result := strings.to_string(buf)
	strings.builder_destroy(&buf)
	return result
}

tile_map_get_pos_x_y :: proc(tile_map: TileMap, x: u32, y: u32) -> Tile {
	index := y * tile_map.width + x
	if !tile_map_is_index_within(tile_map, index) {
		panic(
			fmt.aprintf(
				"Cannot index tile_map with a position out of bounds (x: %v, y: %v)",
				x,
				y,
			),
		)
	}
	return tile_map.tiles[index]
}

tile_map_get_pos_vec2 :: proc(tile_map: TileMap, vec: Vector2) -> Tile {
	return tile_map_get_pos_x_y(tile_map, vec.x, vec.y)
}

tile_map_get_pos :: proc {
	tile_map_get_pos_vec2,
	tile_map_get_pos_x_y,
}

tile_map_set_pos :: proc(tile_map: ^TileMap, x: u32, y: u32, tile: Tile) {
	index := y * tile_map.width + x
	if !tile_map_is_index_within(tile_map^, index) {
		panic(
			fmt.aprintf(
				"Cannot index tile_map with a position out of bounds (x: %v, y: %v)",
				x,
				y,
			),
		)
	}
	tile_map.tiles[index] = tile
}

tile_map_is_index_within :: proc(tile_map: TileMap, index: u32) -> bool {
	return index <= tile_map.height * tile_map.width
}

tile_map_is_pos_within :: proc(tile_map: TileMap, x: u32, y: u32) -> bool {
	if x >= tile_map.width {
		return false
	}
	if y >= tile_map.height {
		return false
	}
	index := y * tile_map.width + x
	return tile_map_is_index_within(tile_map, index)
}

/*
 * Returns a number equals to the number of squares found from this position,
 * the squares have to be from top right to bottom right. The current position
 * defines the tile to look for
 */
find_squares :: proc(tile_map: TileMap, x: u32, y: u32) -> u32 {
	found: u32 = 0
	max_distance := min(tile_map.height, tile_map.width)
	for distance in 1 ..< max_distance {
		tl := new_vec2(x, y)
		tr := new_vec2(x + distance, y)
		br := new_vec2(x + distance, y + distance)
		bl := new_vec2(x, y + distance)
		if !tile_map_is_pos_within(tile_map, br.x, br.y) {
			continue
		}
		tl_tile := tile_map_get_pos(tile_map, tl)
		tr_tile := tile_map_get_pos(tile_map, tr)
		br_tile := tile_map_get_pos(tile_map, br)
		bl_tile := tile_map_get_pos(tile_map, bl)
		if tl_tile == tr_tile && tr_tile == br_tile && br_tile == bl_tile {
			// fmt.printfln("Found square at %v,%v + %v", x, y, distance)
			found += 1
		}
	}
	return found
}

find_all_squares :: proc(tile_map: TileMap) -> u32 {
	found: u32 = 0
	// fmt.println(tile_map_to_string(tile_map))
	for y in 0 ..< tile_map.height {
		for x in 0 ..< tile_map.width {
			current := tile_map_get_pos(tile_map, x, y)
			if current == .Tree {
				found += find_squares(tile_map, x, y)
			}
		}
	}
	// fmt.println(found)
	return found
}

main :: proc() {
	buf: [32768]byte
	n, err := os.read(os.stdin, buf[:])
	if err != nil {
		fmt.eprintln("Error reading: ", err)
		return
	}
	str := string(buf[:n])
	tile_map := import_map(str)
	count := find_all_squares(tile_map)
	fmt.fprintln(os.stdout, count)
}

import "core:testing"

@(test)
map_import_test :: proc(t: ^testing.T) {
	map_1 := """
	#...#
	.....
	.....
	.....
	#...#
	"""


	tile_map_1 := import_map(map_1)
	imported_map_1 := tile_map_to_string(tile_map_1)
	// fmt.println(map_1)
	// fmt.println(imported_map_1)
	// testing.expect(t, map_1 == imported_map_1, "Imported map differs from source")
	testing.expect(
		t,
		strings.count(map_1, "#") == strings.count(imported_map_1, "#"),
		"Imported map differs from source",
	)
}

@(test)
map_get_pos_test :: proc(t: ^testing.T) {
	map_1 := """
	#....
	..#..
	...#.
	.#...
	...#.
	"""


	tile_map_1 := import_map(map_1)
	testing.expect(t, tile_map_get_pos(tile_map_1, 0, 0) == .Tree, "Incorrect tile at position")
	testing.expect(t, tile_map_get_pos(tile_map_1, 2, 1) == .Tree, "Incorrect tile at position")
	testing.expect(t, tile_map_get_pos(tile_map_1, 3, 2) == .Tree, "Incorrect tile at position")
	testing.expect(t, tile_map_get_pos(tile_map_1, 1, 3) == .Tree, "Incorrect tile at position")
	testing.expect(t, tile_map_get_pos(tile_map_1, 3, 4) == .Tree, "Incorrect tile at position")
	testing.expect(t, tile_map_get_pos(tile_map_1, 1, 1) == .Ground, "Incorrect tile at position")
	testing.expect(t, tile_map_get_pos(tile_map_1, 3, 0) == .Ground, "Incorrect tile at position")
	testing.expect(t, tile_map_get_pos(tile_map_1, 2, 2) == .Ground, "Incorrect tile at position")

	square_count := find_all_squares(tile_map_1)
	testing.expect_value(t, square_count, 0)
}

@(test)
one_square_maps_test_1 :: proc(t: ^testing.T) {
	map_1 := """
	#...#
	.....
	.....
	.....
	#...#
	"""


	tile_map_1 := import_map(map_1)
	square_count := find_all_squares(tile_map_1)
	testing.expect_value(t, square_count, 1)
}

@(test)
one_square_maps_test_2 :: proc(t: ^testing.T) {
	map_1 := """
	.#..#
	.....
	.....
	.#..#
	.....
	"""


	tile_map_1 := import_map(map_1)
	square_count := find_all_squares(tile_map_1)
	testing.expect_value(t, square_count, 1)
}

@(test)
one_square_maps_test_3 :: proc(t: ^testing.T) {
	map_1 := """
	.....
	.....
	.##..
	.##..
	.....
	"""


	tile_map_1 := import_map(map_1)
	square_count := find_all_squares(tile_map_1)
	testing.expect_value(t, square_count, 1)
}

@(test)
one_square_maps_test_4 :: proc(t: ^testing.T) {
	map_1 := """
	#.###
	.##.#
	##.##
	.#.#.
	.##.#
	"""


	tile_map_1 := import_map(map_1)
	square_count := find_all_squares(tile_map_1)
	testing.expect_value(t, square_count, 1)
}

@(test)
two_square_maps_test_1 :: proc(t: ^testing.T) {
	map_1 := """
	#..#
	.##.
	.##.
	#..#
	"""


	tile_map_1 := import_map(map_1)
	square_count := find_all_squares(tile_map_1)
	testing.expect_value(t, square_count, 2)
}

@(test)
five_square_maps_test_1 :: proc(t: ^testing.T) {
	map_1 := """
	#.#.#
	.....
	#.#.#
	.....
	#.#.#
	"""


	tile_map_1 := import_map(map_1)
	square_count := find_all_squares(tile_map_1)
	testing.expect_value(t, square_count, 5)
}

@(test)
thirty_square_maps_test_1 :: proc(t: ^testing.T) {
	map_1 := """
	#####
	#####
	#####
	#####
	#####
	"""


	tile_map_1 := import_map(map_1)
	square_count := find_all_squares(tile_map_1)
	testing.expect_value(t, square_count, 30)
}
