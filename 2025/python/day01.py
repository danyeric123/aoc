import os

START_NUM = 50

def main():
    lines = get_input()
    parsed_lines = parse_lines(lines)
    part_1 = solve_part_1(parsed_lines)
    print(f"Part 1: {part_1}")
    part_2 = solve_part_2(parsed_lines)
    print(f"Part 2: {part_2}")


def get_input() -> list[str]:
    # Get input file based on the name of current file
    # Note: input file needs to be in inputs/ sister directory of the current file
    input_file = os.path.join(os.path.dirname(__file__), "..", "inputs", os.path.basename(__file__).replace(".py", ".txt"))
    with open(input_file, "r") as f:
        lines = f.read().splitlines()
    return lines


def parse_line(line: str) -> tuple[str, int]:
    direction, steps = line[0], int(line[1:])
    return direction, steps

def parse_lines(lines: list[str]) -> list[tuple[str, int]]:
    return [parse_line(line) for line in lines]

def solve_part_1(lines: list[tuple[str, int]]) -> int:

    num_zeroes = 0
    num = START_NUM
    
    for direction, steps in lines:
        if direction == "R":
            num = (num + steps) % 100
        elif direction == "L":
            num = (num - steps) % 100

        if num == 0:
            num_zeroes += 1

    return num_zeroes

def solve_part_2(lines: list[tuple[str, int]]) -> int:
    num_passed_zeroes = 0
    num = START_NUM

    for direction, steps in lines:
        if direction == "R":
            num_passed_zeroes += (num + steps) // 100 if (num + steps) > 100 else 0
        elif direction == "L":
            num_passed_zeroes += (num - steps) // 100 if (num - steps) <= 0 else 0

    return num_passed_zeroes


if __name__ == "__main__":
    main()

