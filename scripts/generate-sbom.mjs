import { execSync } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';

const targetRev = process.env.SHIELDPLUS_REVISION_DIR || 'revisions/Revision_14';
const evidenceDir = resolve(targetRev, 'evidence');
mkdirSync(evidenceDir, { recursive: true });

const cargoMetaRaw = execSync('cargo metadata --locked --offline --filter-platform x86_64-pc-windows-msvc --format-version 1', {
  maxBuffer: 32 * 1024 * 1024,
  encoding: 'utf8',
});
const cargoMeta = JSON.parse(cargoMetaRaw);
const npmLock = JSON.parse(readFileSync(resolve('apps/desktop/package-lock.json'), 'utf8'));

const packages = [];
const licenseLines = [
  '# Third-Party Software Notices and Licenses',
  '',
  'Generated directly from locked Cargo and npm manifests (`Cargo.lock`, `apps/desktop/package-lock.json`).',
  '',
  '## Rust Crates',
  '| Crate | Version | License |',
  '|---|---|---|',
];

for (const pkg of cargoMeta.packages) {
  const lic = pkg.license || pkg.license_file || 'NOASSERTION';
  packages.push({
    SPDXID: `SPDXRef-Cargo-${pkg.name.replace(/[^A-Za-z0-9.-]/g, '-')}-${pkg.version}`,
    name: `cargo:${pkg.name}`,
    versionInfo: pkg.version,
    downloadLocation: pkg.source || 'NOASSERTION',
    filesAnalyzed: false,
    licenseConcluded: lic,
    licenseDeclared: lic,
  });
  if (pkg.source) {
    licenseLines.push(`| ${pkg.name} | ${pkg.version} | ${lic} |`);
  }
}

licenseLines.push('', '## Desktop npm Packages', '| Package | Version | License |', '|---|---|---|');

for (const [pkgPath, meta] of Object.entries(npmLock.packages || {})) {
  if (!pkgPath || !meta.version) continue;
  const name = pkgPath.replace(/^node_modules\//, '');
  const lic = meta.license || 'NOASSERTION';
  packages.push({
    SPDXID: `SPDXRef-Npm-${name.replace(/[^A-Za-z0-9.-]/g, '-')}-${meta.version}`,
    name: `npm:${name}`,
    versionInfo: meta.version,
    downloadLocation: meta.resolved || 'NOASSERTION',
    filesAnalyzed: false,
    licenseConcluded: lic,
    licenseDeclared: lic,
  });
  licenseLines.push(`| ${name} | ${meta.version} | ${lic} |`);
}

const sbom = {
  spdxVersion: 'SPDX-2.3',
  dataLicense: 'CC0-1.0',
  SPDXID: 'SPDXRef-DOCUMENT',
  name: 'ShieldPlus-0.1.0-alpha.1',
  documentNamespace: 'https://shieldplus.local/spdx/0.1.0-alpha.1',
  creationInfo: {
    created: new Date().toISOString(),
    creators: ['Tool: ShieldPlus-SBOM-Generator'],
  },
  packages,
};

writeFileSync(resolve(evidenceDir, 'sbom-spdx.json'), JSON.stringify(sbom, null, 2) + '\n', 'utf8');
writeFileSync(resolve(evidenceDir, 'LICENSE-THIRD-PARTY.md'), licenseLines.join('\n') + '\n', 'utf8');
console.log(`Generated SBOM with ${packages.length} packages.`);
