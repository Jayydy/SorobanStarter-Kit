# Security Policy

## Reporting Security Vulnerabilities

If you discover a security vulnerability in Soroban Starter Kit, please report it responsibly. **Do not open a public GitHub issue.**

### Report To

Email: **security@stellar-oss.dev**

Include in your report:

- Description of the vulnerability
- Steps to reproduce
- Potential impact
- Suggested fix (if applicable)
- Your contact information

### Response Timeline

- Initial acknowledgment: Within 24 hours
- Investigation: Within 1 week
- Fix and disclosure: Coordinated with reporters
- CVE assignment: If applicable

## Security Support

| Version | Support Status | Until |
|---------|---|---|
| 1.x | Active | TBD |
| 0.x | Limited | TBD |

We recommend always using the latest version for security updates.

## Security Best Practices

When using Soroban Starter Kit:

1. **Keep dependencies updated** - Run `cargo update` regularly
2. **Follow security checklist** - See [docs/security-checklist.md](docs/security-checklist.md)
3. **Review code changes** - Before deployment, review contract code
4. **Test thoroughly** - Aim for >90% test coverage
5. **Audit before mainnet** - Have critical contracts externally audited
6. **Report issues** - Use responsible disclosure for vulnerabilities

## Known Issues

None currently reported.

## Security Headers

Our contracts implement:

- ✅ Admin authorization checks
- ✅ Re-initialization guards
- ✅ Integer overflow protection
- ✅ Proper access controls
- ✅ Event emission for audit trails
- ✅ Input validation

See [security-checklist.md](docs/security-checklist.md) for complete checklist.

## External Audits

Third-party security audits are encouraged. Please disclose audit findings confidentially to security@stellar-oss.dev before public release.

## Acknowledgments

We appreciate security researchers and community members who responsibly report vulnerabilities. We will acknowledge researchers in our security advisories (unless they prefer anonymity).

## Questions?

For security-related questions: security@stellar-oss.dev
For general questions: See [README.md](README.md)
