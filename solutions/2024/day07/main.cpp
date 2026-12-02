#include <charconv>
#include <iostream>
#include <iterator>
#include <optional>
#include <span>
#include <string>
#include <string_view>
#include <vector>

enum class Op {
  ADD,
  MUL,
  CONCAT,
};

struct Equation {
  long long target;
  std::vector<long long> operands;
};

std::optional<long long> parse_int(std::string_view sv) {
  long long value;
  const char *end = sv.data() + sv.size();
  auto [ptr, ec] = std::from_chars(sv.data(), end, value);

  if (ec != std::errc{} || ptr != end)
    return std::nullopt;

  return value;
}

std::optional<Equation> parse_line(std::string_view line) {
  auto colon = line.find(':');
  if (colon == std::string_view::npos) {
    return std::nullopt;
  }

  auto target = parse_int(line.substr(0, colon));
  if (!target) {
    return std::nullopt;
  }

  Equation eq{*target, {}};
  line.remove_prefix(colon + 1);

  while (!line.empty()) {
    if (line.front() == ' ') {
      line.remove_prefix(1);
      continue;
    }
    auto end = line.find(' ');
    auto n = parse_int(line.substr(0, end));
    if (!n) {
      return std::nullopt;
    }
    eq.operands.push_back(*n);
    if (end == std::string_view::npos) {
      break;
    }
    line.remove_prefix(end);
  }

  if (eq.operands.empty()) {
    return std::nullopt;
  }
  return eq;
}

// Work backwards from the target: undo the last operator and recurse on the
// remaining prefix. Most branches die immediately (divisibility / suffix
// checks).
bool reachable(long long target, std::span<const long long> operands,
               std::span<const Op> ops) {
  long long n = operands.back();
  if (operands.size() == 1) {
    return target == n;
  }
  auto rest = operands.first(operands.size() - 1);

  for (Op op : ops) {
    switch (op) {
    case Op::ADD:
      if (target >= n && reachable(target - n, rest, ops)) {
        return true;
      }
      break;
    case Op::MUL:
      if (n == 0) {
        if (target == 0) {
          return true; // anything * 0 == 0
        }
      } else if (target % n == 0 && reachable(target / n, rest, ops)) {
        return true;
      }
      break;
    case Op::CONCAT: {
      long long shift = 10;
      while (shift <= n) {
        shift *= 10;
      }
      if (target >= n && (target - n) % shift == 0 &&
          reachable((target - n) / shift, rest, ops)) {
        return true;
      }
      break;
    }
    }
  }
  return false;
}

long long solve(std::string_view input, std::span<const Op> ops) {
  long long total = 0;

  while (!input.empty()) {
    auto pos = input.find('\n');
    std::string_view line = input.substr(0, pos);
    input.remove_prefix(pos == std::string_view::npos ? input.size() : pos + 1);

    while (!line.empty() && (line.back() == '\r' || line.back() == ' ')) {
      line.remove_suffix(1);
    }
    if (line.empty()) {
      continue;
    }

    auto eq = parse_line(line);
    if (!eq) {
      throw std::runtime_error("malformed line: " + std::string(line));
    }
    if (reachable(eq->target, eq->operands, ops)) {
      total += eq->target;
    }
  }

  return total;
}

int main() {
  const std::string input{std::istreambuf_iterator<char>(std::cin),
                          std::istreambuf_iterator<char>()};

  constexpr Op part1_ops[] = {Op::ADD, Op::MUL};
  constexpr Op part2_ops[] = {Op::ADD, Op::MUL, Op::CONCAT};

  std::cout << "Part 1: " << solve(input, part1_ops) << '\n';
  std::cout << "Part 2: " << solve(input, part2_ops) << '\n';
}