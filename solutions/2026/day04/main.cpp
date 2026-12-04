#include <iostream>
#include <iterator>
#include <ranges>
#include <string>
#include <string_view>
#include <vector>

const int COLORS = 6;
constexpr int UNKNOWN = -1;

int to_id(char c) {
  switch (c) {
  case 'r':
    return 0;
  case 'o':
    return 1;
  case 'y':
    return 2;
  case 'g':
    return 3;
  case 'b':
    return 4;
  case 'v':
    return 5;
  default:
    return 6;
  }
}

bool check(std::size_t k, std::string_view line) {
  std::vector<int> pattern(k, UNKNOWN);

  for (std::size_t i = 0; i < line.size(); ++i) {
    if (line[i] == '?') {
      continue;
    }

    int id = to_id(line[i]);
    std::size_t idx = i % k;

    if (pattern[idx] == UNKNOWN) {
      pattern[idx] = id;
    } else if (pattern[idx] != id) {
      return false;
    }
  }

  return true;
}

int solve(std::string_view line) {
  if (line.empty()) {
    return 0;
  }

  int seen[6] = {};
  int uniq = 0;

  for (char c : line) {
    if (c == '?') {
      continue;
    }

    int id = to_id(c);

    if (id < 0) {
      continue;
    }

    if (!seen[id]) {
      seen[id] = 1;
      ++uniq;
    }
  }

  if (uniq == 0) {
    return 1;
  }

  for (std::size_t k = uniq; k <= line.size(); ++k) {
    if (check(k, line)) {
      return static_cast<int>(k);
    }
  }

  return -1;
}

int part1(const std::string &input) {
  int count = 0;
  for (auto line : std::views::split(input, '\n')) {
    std::string_view view(line.begin(), line.end());
    count += solve(view);
  }

  return count;
}

int part2(const std::string &input) {
  auto chars = std::string_view(input) |
               std::views::filter([](char c) { return c != '\n'; });
  std::string result(chars.begin(), chars.end());

  return solve(result);
}

int main() {
  const std::string input{std::istreambuf_iterator<char>(std::cin),
                          std::istreambuf_iterator<char>()};
  std::cout << "Part 1: " << part1(input) << '\n';
  std::cout << "Part 2: " << part2(input) << '\n';
}