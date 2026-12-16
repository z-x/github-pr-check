# Privacy Policy

**GitHub PR Check** (`github-pr-check`) · Last updated: 2026-12-16

GitHub PR Check is an open-source command-line program that runs entirely on your own computer. It has no server, no account system, no analytics and no telemetry. The author receives no data from it. This policy describes everything the program does with your data.

## Credentials

- The program needs a GitHub token to work. It reads that token from the `GITHUB_PAT`, `GITHUB_TOKEN` or `GH_TOKEN` environment variable. If none is set, it reads a `.env` file in the current directory or next to the executable.
- The token is kept only in the program's memory while it runs. The program never writes it to disk, logs or terminal output, and never sends it anywhere except GitHub (see below).
- The program does not create, change or delete `.env` files or environment variables on your system. You create and manage them, and you can delete them at any time.
- You decide what the token can access. A fine-grained personal access token with read-only access to the repositories you choose is enough. You can revoke the token at any time in your GitHub settings: https://github.com/settings/tokens

## Data accessed

Using your token, the program reads the following from GitHub:

- your GitHub username (login);
- your open pull requests: number, title, URL, draft status, and the repository's name and archived status;
- the CI status of each pull request's latest commit: check-run and status names, states, conclusions and timestamps;
- GitHub Actions workflow runs and jobs for those commits, plus recent successful runs of the same workflows, used to estimate how long running jobs will take.

This can include data from private repositories and from organization repositories if your token has access to them. The program only reads. It never creates, modifies or deletes anything on GitHub.

## Transmission

- The program connects only to the GitHub API at `https://api.github.com`, over HTTPS (TLS). It sends your token in the `Authorization` header of each request, as GitHub requires.
- It contacts no other server. When you press `o` to open a pull request, the program asks your operating system to open the pull request's GitHub URL in your default browser. From then on your browser handles the connection.
- GitHub's handling of your data is covered by the GitHub Privacy Statement: https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement

## Caching and storage

- The data it fetches is kept in the program's memory only, so it can show it on screen and avoid repeating requests. This covers results of completed CI runs and typical job durations, refreshed every 30 minutes.
- Nothing is written to disk. There are no cache files, log files, databases or configuration files written by the program.

## Retention and deletion

All data, including the token, is held only while the program runs. It is discarded as soon as the program exits. There is nothing to delete afterwards. To remove your credentials completely, delete the token from your environment or `.env` file and revoke it on GitHub.

## Sharing and subprocessors

No data is sold, shared or sent to the author or any third party. The only service involved is GitHub, which you already use and to which the requests go directly from your computer. There are no subprocessors.

## Changes and contact

Changes to this policy are published in this file, and its history is visible in the repository. For questions, please open an issue: https://github.com/z-x/github-pr-check/issues
