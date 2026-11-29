#include <bits/stdc++.h>
using namespace std;
void solve()
{
    int n;
    cin >> n;
    vector<int> p(n + 1);
    for (int i = 1; i <= n; i++)
    {
        cin >> p[i];
    }
    int max_depth = 0;
    for (int i = 1; i <= n; i++)
    {
        int curr = i;
        int depth = 1;
        while (p[curr] != -1)
        {
            depth++;
            curr = p[curr];
        }
        max_depth = max(max_depth, depth);
    }
    cout << max_depth << endl;
}
int main()
{
    ios_base::sync_with_stdio(false);
    cin.tie(NULL);
    solve();
    return 0;
}