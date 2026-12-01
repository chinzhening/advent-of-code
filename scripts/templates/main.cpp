#include <iostream>
#include <iterator>
#include <string>

std::string part1(const std::string& input) {
    (void)input;
    return "TODO";
}

std::string part2(const std::string& input) {
    (void)input;
    return "TODO";
}

int main() {
    const std::string input{std::istreambuf_iterator<char>(std::cin),
                            std::istreambuf_iterator<char>()};
    std::cout << "Part 1: " << part1(input) << '\n';
    std::cout << "Part 2: " << part2(input) << '\n';
}