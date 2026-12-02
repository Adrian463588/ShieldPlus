import { execSync } from 'node:child_process';
import { createHash, randomUUID } from 'node:crypto';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';

const defaultEvidenceDir = process.env.SHIELDPLUS_REVISION_DIR
  ? resolve(process.env.SHIELDPLUS_REVISION_DIR, 'evidence')
  : 'target/release-evidence';
const evidenceDir = resolve(process.argv[2] ?? defaultEvidenceDir);
mkdirSync(evidenceDir, { recursive: true });

const cargoMetaRaw = execSync('cargo metadata --locked --filter-platform x86_64-pc-windows-msvc --format-version 1', {
  maxBuffer: 32 * 1024 * 1024,
  encoding: 'utf8',
});
const cargoMeta = JSON.parse(cargoMetaRaw);
const npmLock = JSON.parse(readFileSync(resolve('apps/desktop/package-lock.json'), 'utf8'));
const desktopManifest = JSON.parse(readFileSync(resolve('apps/desktop/src-tauri/tauri.conf.json'), 'utf8'));
const version = process.argv[3] ?? desktopManifest.version;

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
  const lic = pkg.license || 'NOASSERTION';
  packages.push({
    SPDXID: `SPDXRef-Cargo-${pkg.name.replace(/[^A-Za-z0-9.-]/g, '-')}-${pkg.version}`,
    name: `cargo:${pkg.name}`,
    versionInfo: pkg.version,
    downloadLocation: pkg.source?.startsWith('registry+')
      ? `https://crates.io/api/v1/crates/${pkg.name}/${pkg.version}/download`
      : 'NOASSERTION',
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
  const id = createHash('sha256').update(pkgPath).digest('hex').slice(0, 16);
  packages.push({
    SPDXID: `SPDXRef-Npm-${id}`,
    name: `npm:${name}`,
    versionInfo: meta.version,
    downloadLocation: meta.resolved || 'NOASSERTION',
    filesAnalyzed: false,
    licenseConcluded: lic,
    licenseDeclared: lic,
    comment: meta.dev ? 'Development dependency' : 'Production dependency',
  });
  licenseLines.push(`| ${name} | ${meta.version} | ${lic} |`);
}

const sbom = {
  spdxVersion: 'SPDX-2.3',
  dataLicense: 'CC0-1.0',
  SPDXID: 'SPDXRef-DOCUMENT',
  name: `ShieldPlus-${version}`,
  documentNamespace: `https://github.com/Adrian463588/ShieldPlus/spdx/${version}/${randomUUID()}`,
  creationInfo: {
    created: new Date().toISOString().replace(/\.\d+Z$/, 'Z'),
    creators: ['Tool: ShieldPlus-SBOM-Generator'],
  },
  packages,
  relationships: packages.map(pkg => ({
    spdxElementId: 'SPDXRef-DOCUMENT',
    relationshipType: 'DESCRIBES',
    relatedSpdxElement: pkg.SPDXID,
  })),
};

writeFileSync(resolve(evidenceDir, 'sbom-spdx.json'), JSON.stringify(sbom, null, 2) + '\n', 'utf8');
writeFileSync(resolve(evidenceDir, 'LICENSE-THIRD-PARTY.md'), licenseLines.join('\n') + '\n', 'utf8');
console.log(`Generated SBOM with ${packages.length} packages.`);
