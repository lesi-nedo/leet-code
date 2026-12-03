#include <cmath>
#include <vector>
#include <iostream>

using namespace std;

int longestSubsequence(const string& s, const int k) {
    int res {0};
    auto b {static_cast<int>(s.size())-1};
    int sum_till_now {0};
    for (int exp {b}; exp >= 0; exp--) {
        if (s[exp]-'0' == 0 )
            ++res;
        else if (b-exp <= 31 && sum_till_now + static_cast<int>(pow(2, b-exp)) <= k) {
            ++res;
            sum_till_now += static_cast<int>(pow(2, b-exp));
        }

    }

    return res;
}

int main() {

    vector<pair<string,int>> tests {
        // {{"1001010"}, 5},
        {{"00101001"}, 1}
    };

    for (auto& [s, k]: tests) {
        auto res {longestSubsequence(s, k)};

        cout << "RES: " << res << endl;
    }

    return 0;
}