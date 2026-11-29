#include <bits/stdc++.h>
using namespace std;
void solve()
{
    int n, k;
    cin >> n >> k;
    int best_start = 0;
    int best_start_sum = 0;
    int sum = 0;
    int window_size = 0;
    vector<int> heights(n);
    for (int i = 0; i < n; i++)
    {
        int h;
        cin >> h;
        heights[i] = h;
        if (window_size < k)
        {
            best_start_sum += h;
            sum += h;
            window_size++;
        }
        else
        {
            sum += h;
            sum -= heights[i - k];
            if (best_start_sum > sum)
            {
                best_start_sum = sum;
                best_start = i - k + 1;
            }
        }
    }
    cout << best_start + 1 << endl;
}
int main()
{
    ios_base::sync_with_stdio(false);
    cin.tie(NULL);
    solve();
    return 0;
}