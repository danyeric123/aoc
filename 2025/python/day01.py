import os
from dataclasses import dataclass


@dataclass
class Move:
    direction: str
    steps: int


def main():
    lines = get_input()
    moves = parse_moves(lines)

    starting_position = 50
    part_1 = solve_part_1(moves, starting_position)
    print(f"Part 1: {part_1}")

    part_2 = solve_part_2(moves, starting_position)
    print(f"Part 2: {part_2}")


def get_input() -> list[str]:
    input_file = os.path.join(
        os.path.dirname(__file__),
        "..",
        "inputs",
        os.path.basename(__file__).replace(".py", ".txt"),
    )
    with open(input_file, "r") as f:
        return f.read().splitlines()


def parse_move(line: str) -> Move:
    return Move(direction=line[0], steps=int(line[1:]))


def parse_moves(lines: list[str]) -> list[Move]:
    return [parse_move(line) for line in lines]


def solve_part_1(moves: list[Move], start_position: int) -> int:
    """Count how many times we land exactly on position 0."""
    zero_count = 0
    position = start_position

    for move in moves:
        position = rotate(position, move)
        if position == 0:
            zero_count += 1

    return zero_count


def rotate(position: int, move: Move) -> int:
    """Rotate the dial and return the new position."""
    if move.direction == "R":
        return (position + move.steps) % 100
    else:  # "L"
        return (position - move.steps) % 100


def solve_part_2(moves: list[Move], start_position: int) -> int:
    """Count how many times we pass through or land on position 0."""
    zeros_passed = 0
    position = start_position

    for move in moves:
        zeros_passed += count_zero_crossings(position, move)
        position = rotate(position, move)

    return zeros_passed


def count_zero_crossings(position: int, move: Move) -> int:
    """Count how many times we cross or land on 0 during this move."""
    # Handle complete cycles (every 100 steps crosses 0 once)
    full_cycles = move.steps // 100
    remaining_steps = move.steps % 100

    crossings = full_cycles

    # Check if remaining steps cause us to cross 0
    if remaining_steps > 0:
        if move.direction == "R":
            # Cross 0 if we go past 99 (wrapping from 99 to 0)
            if position + remaining_steps >= 100:
                crossings += 1
        else:  # "L"
            # Cross 0 if we go below 0 (wrapping from 0 to 99)
            if position - remaining_steps < 0:
                crossings += 1

    return crossings


if __name__ == "__main__":
    main()
