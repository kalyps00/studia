#include <bits/stdc++.h>
using namespace std;
void solve()
{

    int n;
    cin >> n;
    vector<bool> to_remove(n + 1, true);
    for (int i = 1; i <= n; i++)
    {
        int p, c;
        cin >> p >> c;
        if (c == 0)
        {
            to_remove[i] = false;
            if (p != -1)
            {
                to_remove[p] = false;
            }
        }
    }
    int removed_children = 0;
    for (int i = 1; i <= n; i++)
    {
        if (to_remove[i])
        {
            cout << i << " ";
            removed_children++;
        }
    }
    if (removed_children == 0)
    {
        cout << -1 << endl;
    }
}
int main()
{
    ios_base::sync_with_stdio(false);
    cin.tie(NULL);
    solve();
    return 0;
}