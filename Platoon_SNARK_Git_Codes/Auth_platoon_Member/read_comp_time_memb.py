import re

filename = "60_Veh.txt"

pattern = r"Proof computation time:\s*([0-9.]+)"

count = 0
times = []

with open(filename, "r") as f:
    for line_num, line in enumerate(f, start=1):
        match = re.search(pattern, line)
        if match:
            value = float(match.group(1))
            times.append(value)
            count += 1
            print(f"Line {line_num}: {line.strip()}")

print(f"\nTotal matches found: {count}")

if times:
    print(f"Sum of times: {sum(times)}")
    print(f"Average time: {sum(times)/len(times)}")