#include <bits/stdc++.h>
using namespace std;

void solve()
{
    int n;
    cin >> n;

    vector<int> count(26, 0);
    for (int i = 0; i < n; i++)
    {
        string name;
        cin >> name;
        count[name[0] - 'a']++;
    }

    int answer = 0;
    for (int students : count)
    {
        int first_class = students / 2;
        int second_class = students - first_class;
        answer += first_class * (first_class - 1) / 2;
        answer += second_class * (second_class - 1) / 2;
    }

    cout << answer << "\n";
}

int main()
{
    ios_base::sync_with_stdio(false);
    cin.tie(NULL);
    solve();
    return 0;
}