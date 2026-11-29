#include <bits/stdc++.h>
using namespace std;

void solve()
{
    int n, m, k;
    cin >> n >> m >> k;
    vector<int> cards(k);
    for (int i = 0; i < k; i++)
    {
        cin >> cards[i];
    }

    int free_spaces = n * m - 3;
    vector<bool> cards_on_table(k + 1, false);
    int end_stack = k;

    for (int i = 0; i < k; i++)
    {
        if (cards[i] == end_stack)
        {
            end_stack--;
            while (cards_on_table[end_stack])
            {
                cards_on_table[end_stack] = false;
                end_stack--;
                free_spaces++;
            }
        }
        else
        {
            cards_on_table[cards[i]] = true;
            free_spaces--;
        }

        if (free_spaces == 0)
        {
            cout << "TIDAK\n";
            return;
        }
    }

    cout << "YA\n";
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