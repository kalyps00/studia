#include <bits/stdc++.h>
using namespace std;
void solve()
{
    string s;
    cin >> s;
    if (s == "()")
    {
        cout << "NO" << endl;
        return;
    }
    cout << "YES" << endl;
    string res_type_1 = "";
    string res_type_2 = "";
    for (int i = 0; i < s.size() * 2; i++)
    {
        if (i % 2 == 0)
        {
            res_type_1 += "(";
        }
        else
        {
            res_type_1 += ")";
        }
        if (i < s.size())
        {
            res_type_2 += "(";
        }
        else
        {
            res_type_2 += ")";
        }
    }
    if (res_type_1.find(s) == string::npos)
    {
        cout << res_type_1 << endl;
    }
    else
    {
        cout << res_type_2 << endl;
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