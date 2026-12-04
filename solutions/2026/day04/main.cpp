#include <algorithm>
#include <array>
#include <bit>
#include <cstdint>
#include <iostream>
#include <iterator>
#include <ranges>
#include <string>
#include <string_view>
#include <vector>

namespace {

using Mask = std::uint8_t;

const int ANCHORS = 2;

constexpr auto LUT = [] {
  std::array<std::uint8_t, 256> t{};

  t[9] = 1;
  t[7] = 2;
  t[12] = 4;
  t[3] = 8;
  t[1] = 16;
  t[11] = 32;
  // all else 0
  return t;
}();

constexpr Mask to_mask(char c) noexcept {
  return LUT[(static_cast<unsigned char>(c) >> 1) & 0x0F];
}

bool check(const std::vector<Mask> &m, std::vector<Mask> &p, std::size_t k) {
  const std::size_t n = m.size();
  std::copy_n(m.data(), k, p.data());

  for (std::size_t start = k; start < n; start += k) {
    const std::size_t len = std::min(k, n - start);
    const Mask *src = m.data() + start;
    Mask bad = 0;
    for (std::size_t j = 0; j < len; ++j) {
      const Mask v = p[j] | src[j];
      p[j] = v;
      bad |= v & static_cast<Mask>(v - 1);
    }
    if (bad)
      return false;
  }
  return true;
}

int solve(std::string_view line) {
  std::vector<Mask> m;
  m.reserve(line.size());

  Mask seen = 0;

  for (const char c : line) {
    if (c == '\n')
      continue;
    const Mask v = to_mask(c);
    m.push_back(v);
    seen |= v;
  }

  const std::size_t n = m.size();
  std::vector<Mask> pattern(n);

  std::size_t k = std::max<std::size_t>(std::popcount(seen), 1);

  // Fast path: small answers skip the cost of building the sieve
  for (const std::size_t end = std::min(n, k + 7); k < end; ++k)
    if (check(m, pattern, k))
      return k;

  std::vector<Mask> bad(n, 0);
  int anchors = 0;
  for (std::size_t i = 0; i < n && anchors < ANCHORS; ++i) {
    if (!m[i])
      continue;
    ++anchors;
    const Mask other = static_cast<Mask>(~m[i]);
    for (std::size_t d = 1; d < n - i; ++d)
      bad[d] |= m[i + d] & other;
  }

  for (; k < n; ++k) {
    bool rejected = false;
    for (std::size_t d = k; d < n && !rejected; d += k)
      rejected = bad[d] != 0;
    if (!rejected && check(m, pattern, k))
      return k;
  }
  return n;
}

int part1(const std::string &input) {
  int count = 0;
  for (auto line : std::views::split(input, '\n')) {
    std::string_view view(line.begin(), line.end());
    count += solve(view);
  }

  return count;
}

int part2(const std::string &input) { return solve(input); }

} // namespace

int main() {
  const std::string input{std::istreambuf_iterator<char>(std::cin),
                          std::istreambuf_iterator<char>()};
  std::cout << "Part 1: " << part1(input) << '\n';
  std::cout << "Part 2: " << part2(input) << '\n';
}
