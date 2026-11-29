#include <bits/stdc++.h>
using namespace std;

void solve()
{
    int n;
    cin >> n;
    vector<int> a(n);
    vector<int> a_freq(n, 0);

    for (int i = 0; i < n; i++)
    {
        cin >> a[i];
        a_freq[a[i]]++;
    }

    int mex = 0;
    while (mex < n && a_freq[mex] > 0)
    {
        mex++;
    }

    vector<bool> used(n, false);
    int left = -1;
    int curr_mex = 0;

    for (int i = 0; i < n; i++)
    {
        used[a[i]] = true;

        while (curr_mex < n && used[curr_mex])
        {
            curr_mex++;
        }

        if (curr_mex == mex)
        {
            left = i;
            break;
        }
    }

    if (left == -1 || left == n - 1)
    {
        cout << -1 << "\n";
        return;
    }

    used.assign(n, false);
    curr_mex = 0;
    for (int i = left + 1; i < n; i++)
    {
        used[a[i]] = true;

        while (curr_mex < n && used[curr_mex])
        {
            curr_mex++;
        }
    }

    if (curr_mex == mex)
    {
        cout << 2 << "\n";
        cout << 1 << " " << left + 1 << "\n";
        cout << left + 2 << " " << n << "\n";
    }
    else
    {
        cout << -1 << "\n";
    }
}

int main()
{
    ios_base::sync_with_stdio(false);
    cin.tie(NULL);

    int t;
    cin >> t;
    while (t--)
    {
        solve();
    }
    return 0;
}