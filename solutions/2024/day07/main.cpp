#include <charconv>
#include <iostream>
#include <iterator>
#include <string>
#include <string_view>
#include <vector>

class Equation {
  long long test_value;
  std::vector<long long> operands;

private:
  Equation(long long v, std::vector<long long> ops)
      : test_value(v), operands(ops) {}

public:
  long long get_test_value() { return test_value; }

  bool test() { return dfs(1, operands[0]); }

  bool dfs(int i, long long current) {
    if (current > test_value) {
      return false;
    }

    if (i == operands.size()) {
      return current == test_value;
    }

    // Try + and then try *
    return dfs(i + 1, current + operands[i]) ||
           dfs(i + 1, current * operands[i]);
  }

  static Equation from(const std::string_view &line);
};

long long parse_int(std::string_view sv) {
  long long value;
  std::from_chars(sv.data(), sv.data() + sv.size(), value);
  return value;
}

Equation Equation::from(const std::string_view &line) {
  auto colon_pos = line.find(':');
  std::string_view sv = line.substr(0, colon_pos);
  long long test_value = parse_int(sv);

  std::string_view remaining =
      line.substr(colon_pos + 2, line.size() - colon_pos - 2);

  std::vector<long long> operands;

  while (!remaining.empty()) {
    auto pos = remaining.find(' ');
    std::string_view sv = remaining.substr(0, pos);
    operands.push_back(parse_int(sv));

    if (pos == std::string_view::npos) {
      break;
    }

    remaining.remove_prefix(pos + 1);
  }

  return Equation(test_value, operands);
}

std::string part1(const std::string &input) {
  std::string_view remaining(input);
  std::string_view line;

  long long calibration_result = 0LL;

  while (!remaining.empty()) {
    auto pos = remaining.find('\n');
    std::string_view line = remaining.substr(0, pos);
    auto eq = Equation::from(line);

    if (eq.test()) {
      calibration_result += eq.get_test_value();
    }

    if (pos == std::string_view::npos) {
      break;
    }

    remaining.remove_prefix(pos + 1);
  }

  return std::to_string(calibration_result);
}

std::string part2(const std::string &input) {
  (void)input;
  return "TODO";
}

int main() {
  const std::string input{std::istreambuf_iterator<char>(std::cin),
                          std::istreambuf_iterator<char>()};
  std::cout << "Part 1: " << part1(input) << '\n';
  std::cout << "Part 2: " << part2(input) << '\n';
}