#include <bits/stdc++.h>
using namespace std;

int dfs(vector<vector<int>> &board, vector<vector<bool>> &visited, int n, int m, int i, int j)
{
    if (i < 0 || i >= n || j < 0 || j >= m || board[i][j] == 0 || visited[i][j])
    {
        return 0;
    }
    visited[i][j] = true;
    int count = 1;
    count += dfs(board, visited, n, m, i + 1, j);
    count += dfs(board, visited, n, m, i - 1, j);
    count += dfs(board, visited, n, m, i, j + 1);
    count += dfs(board, visited, n, m, i, j - 1);
    return count;
}
bool check_removal(vector<vector<int>> &board, int n, int m, int full_squares)
{
    int visited_count = 0;
    vector<vector<bool>> visited(n, vector<bool>(m, false));
    for (int i = 0; i < n; i++)
    {
        for (int j = 0; j < m; j++)
        {
            visited[i][j] = false;
        }
    }
    int start_i = -1, start_j = -1;
    for (int i = 0; i < n; i++)
    {
        for (int j = 0; j < m; j++)
        {
            if (board[i][j] == 1)
            {
                start_i = i;
                start_j = j;
                break;
            }
        }
        if (start_i != -1)
        {
            break;
        }
    }
    if (start_i != -1)
    {
        visited_count = dfs(board, visited, n, m, start_i, start_j);
    }
    if (visited_count == full_squares)
    {
        return false;
    }
    return true;
}
void solve()
{

    int n, m;
    cin >> n >> m;
    vector<vector<int>> board(n + 1, vector<int>(m + 1));
    int full_squares = 0;
    for (int i = 0; i < n; i++)
    {
        for (int j = 0; j < m; j++)
        {
            char c;
            cin >> c;
            if (c == '#')
            {
                board[i][j] = 1;
                full_squares++;
            }
        }
    }
    if (full_squares < 3)
    {
        cout << -1 << endl;
        return;
    }
    for (int i = 0; i < n; i++)
    {
        for (int j = 0; j < m; j++)
        {
            if (board[i][j] == 1)
            {
                board[i][j] = 0;
                if (check_removal(board, n, m, full_squares - 1))
                {
                    cout << 1 << endl;
                    return;
                }
                board[i][j] = 1;
            }
        }
    }
    cout << 2 << endl;
}
int main()
{
    ios_base::sync_with_stdio(false);
    cin.tie(NULL);
    solve();
    return 0;
}