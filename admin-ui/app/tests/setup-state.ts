/* The /setup/state.json of a box that serves TLS with its own certificate.
 * The wizard shows its trust step only then (trustFulfilled in
 * useActiveSteps), so checks that walk through that step stub this. */
export function trustedState(): Record<string, unknown> {
  return {
    hostName: 'mattbox',
    fqdn: 'mattbox.local',
    address: '192.168.122.56',
    tls: true,
    certificate: {
      url: '/setup/losos-ca.crt',
      fingerprint: 'sha256:' + 'ab'.repeat(32),
      fingerprintDisplay: 'AB:'.repeat(31) + 'AB',
      expires: '2028-01-01T00:00:00Z',
      install: { node: '/setup/trust.ts', ps1: '/setup/trust.ps1' },
    },
  };
}
