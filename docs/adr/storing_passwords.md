# ADR: Password Storage

## Decision

Store passwords in the OS keyring via the `keyring` crate (v3). Company and username are persisted
in a JSON file (`~/.config/icapmon/credentials.json`); passwords are stored separately in the
platform's secret store:

- **Linux**: GNOME Keyring / KDE Wallet (D-Bus Secret Service API)
- **Windows**: Windows Credential Manager (DPAPI)
- **macOS**: Keychain Services

Keyed by service `"icapmon"` with entry `"username@company"`.

## Alternatives Considered

| Option | Why skipped |
|---|---|
| **Encrypted file with master password** | Rolls own crypto storage; easy to get wrong, adds UX friction (master password prompt) |
| **Encrypted file with OS-derived key** | Still requires manual key management; keyring already handles this |
| **Token-based (OAuth2 refresh tokens)** | Requires server-side support we don't control yet; good future option |
| **Plain-text with file permissions** | Any user-level process can read it; insufficient for real credentials |
| **No password storage** | Already had this; users wanted credential prefill to reduce login friction |

## Trade-offs Accepted

- Requires a running keyring daemon on Linux (not available on headless/minimal installs). Falls
  back gracefully to empty password on retrieval failure.
- Passwords are accessible to any process running as the same OS user that can talk to the keyring.
  This is the same trust boundary as browsers and other desktop apps.
