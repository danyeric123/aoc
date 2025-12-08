"""
Advent of Code 2025 - Day 1: Secret Entrance

Problem: Opening a combination safe with a circular dial (0-99).
- The dial starts at position 50
- Instructions are given as rotations: 'L' (left/counterclockwise) or 'R' (right/clockwise)
- Moving left decrements the position (with wraparound: 0 -> 99)
- Moving right increments the position (with wraparound: 99 -> 0)

Part 1: Count how many times the dial lands exactly on 0 after completing each rotation.
Part 2: Count how many times the dial points at 0 during any individual click,
        including all the intermediate positions during a rotation.
"""

import os
from dataclasses import dataclass


@dataclass
class Move:
    direction: str  # 'L' for left, 'R' for right
    steps: int  # Number of clicks to rotate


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
    """
    Count how many times we land exactly on position 0 after completing a rotation.

    This only counts the final position after each move, not the intermediate
    positions during the rotation.
    """
    zero_count = 0
    position = start_position

    for move in moves:
        # Complete the rotation and check if we ended up at 0
        position = rotate(position, move)
        if position == 0:
            zero_count += 1

    return zero_count


def rotate(position: int, move: Move) -> int:
    """
    Rotate the dial and return the final position after the move.

    The dial is circular (0-99), so we use modulo arithmetic for wraparound.
    - Right (R): increment position
    - Left (L): decrement position
    """
    if move.direction == "R":
        return (position + move.steps) % 100
    else:  # "L"
        return (position - move.steps) % 100


def solve_part_2(moves: list[Move], start_position: int) -> int:
    """
    Count how many times we pass through or land on position 0 during any click.

    Unlike Part 1, this counts every single click that lands on 0, including
    intermediate positions during a rotation. For example, if we rotate from
    position 98 to position 2 (going right 4 steps), we pass through 98->99->0->1->2,
    so position 0 is counted once.
    """
    zeros_passed = 0
    position = start_position

    for move in moves:
        # Count how many times we hit 0 during this rotation
        zeros_passed += count_zero_crossings(position, move)
        # Update our position for the next move
        position = rotate(position, move)

    return zeros_passed


def count_zero_crossings(position: int, move: Move) -> int:
    """
    Count how many times we pass through or land on 0 during this move.

    This uses mathematical reasoning to avoid simulating every single click:
    - We calculate when the FIRST time we'd hit 0 is
    - Then we count how many additional times we'd hit 0 (every 100 steps after)

    Example: Starting at position 50, rotating R1000
    - First hit 0 at step 50 (position 50 + 50 = 100 % 100 = 0)
    - Then hit 0 again every 100 steps: at 150, 250, 350, ..., 950
    - Total: 10 times we pass through 0
    """
    if move.steps == 0:
        return 0

    count = 0

    if move.direction == "R":
        # Moving right: we hit 0 when (position + k) % 100 == 0 for some step k
        # This happens when k = 100 - position (first time)
        # Then every 100 steps after that
        first_crossing = (100 - position) % 100
        if first_crossing == 0:
            # We're already at 0; next crossing is a full rotation away
            first_crossing = 100

        if first_crossing <= move.steps:
            # Calculate: 1 (for first crossing) + how many more complete rotations
            count = 1 + (move.steps - first_crossing) // 100
    else:  # "L"
        # Moving left: we hit 0 when (position - k) % 100 == 0 for some step k
        # This happens when k = position (first time)
        # Then every 100 steps after that
        first_crossing = position if position > 0 else 100

        if first_crossing <= move.steps:
            # Calculate: 1 (for first crossing) + how many more complete rotations
            count = 1 + (move.steps - first_crossing) // 100

    return count


if __name__ == "__main__":
    main()
