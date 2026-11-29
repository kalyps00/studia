#include <bits/stdc++.h>
using namespace std;

void solve()
{
    int n;
    cin >> n;
    vector<int> a(n);
    for (int i = 0; i < n; i++)
        cin >> a[i];

    sort(a.begin(), a.end());

    vector<int> ans(n);
    int idx = 0;
    for (int i = 1; i < n; i += 2)
    {
        ans[i] = a[idx];
        idx++;
    }
    for (int i = 0; i < n; i += 2)
    {
        ans[i] = a[idx];
        idx++;
    }

    cout << (n - 1) / 2 << "\n";
    for (int i = 0; i < n; i++)
    {
        cout << ans[i] << " ";
    }
    cout << "\n";
}

int main()
{
    ios_base::sync_with_stdio(false);
    cin.tie(NULL);
    solve();
    return 0;
}