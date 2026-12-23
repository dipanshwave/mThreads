# Security policy

## Supported versions

Security fixes go into the latest release and the `main` branch.

## Reporting a vulnerability

**Don't open a public issue for security problems.** Use GitHub's private reporting: **Security → Report a vulnerability** on the repository page. Please include:

- what the problem is and where it is (file, transform, file format);
- steps or a sample file that reproduces it;
- the impact you expect, for example code execution, a crash, or a leaked API key.

You should hear back within a few days. Once a fix is released we will credit you, unless you'd rather stay anonymous.

## Areas we care most about

- **File parsing**: `.mtgx`, `.mtgl`, `.mtz`, `.graphml`, `.zip`, `.xlsx`, `.csv`. Crafted files should never crash the app badly, write outside the chosen folder (zip-slip), or use unbounded memory (zip bombs, XML entity expansion).
- **Local transforms** run commands the *user* configured. A bug that lets a graph file or a remote response choose or change those commands is a vulnerability.
- **API keys** live in the settings file. They must never be written into exported graphs, reports or logs. The log already hides `key=` and `token=` query parameters.
- **HTML/SVG/PDF exports**: entity values come from untrusted sources and must be escaped.
