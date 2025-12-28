import os
import time
from functools import wraps


def timing_decorator(func):
    """Decorator to measure and print execution time of a function."""
    @wraps(func)
    def wrapper(*args, **kwargs):
        start_time = time.perf_counter()
        result = func(*args, **kwargs)
        end_time = time.perf_counter()
        elapsed_time = end_time - start_time
        print(f"{func.__name__} took {elapsed_time:.6f} seconds")
        return result
    return wrapper


def main():
    lines = get_input()
    parsed = parse_input(lines)
    
    part_1 = solve_part_1(parsed)
    print(f"Part 1: {part_1}")
    
    part_2 = solve_part_2(parsed)
    print(f"Part 2: {part_2}")
    
def get_input() -> list[str]:
    input_file = os.path.join(
        os.path.dirname(__file__),
        "..",
        "inputs",
        os.path.basename(__file__).replace(".py", ".txt"),
    )
    with open(input_file, "r") as f:
        return f.read().strip().split(",")

def parse_input(lines: list[str]) -> list[list[int]]:
    return [line.split("-") for line in lines]
  
@timing_decorator
def solve_part_1(lines: list[list[int]]) -> int:
    # Find repeating numbers in the range, e.g. 1212, 1010, 55, 11, 22
    # then add them up
    total = 0
    for line in lines:
        for i in range(int(line[0]), int(line[1]) + 1):
            if str(i)[:len(str(i))//2] == str(i)[len(str(i))//2:]:
                total += i
    return total

@timing_decorator
def solve_part_2(lines: list[list[int]]) -> int:
    # Find numbers that are made of a repeating pattern at least twice
    # e.g. 565656 (56 repeated 3 times), 111 (1 repeated 3 times), 
    # 12121212 (12 repeated 4 times), 1234512345 (12345 repeated 2 times)
    
    total = 0
    for line in lines:
        for i in range(int(line[0]), int(line[1]) + 1):
            str_i = str(i)
            num_len = len(str_i)
            for pattern_length in range(1, num_len // 2 + 1):
                if num_len % pattern_length != 0:
                    continue
                pattern = str_i[:pattern_length]
                if pattern * (num_len // pattern_length) == str_i:
                    total += i
                    break
            
    return total


if __name__ == "__main__":
    main()
    