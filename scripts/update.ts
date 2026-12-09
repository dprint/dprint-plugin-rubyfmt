/**
 * Checks for a new rubyfmt release and, when there is one, bumps the
 * dependency and runs the checks. It doesn't commit or publish anything: the
 * daily maintenance automation runs it locally, then does any fixing, review,
 * PR and release itself.
 *
 * Exits with code 1 when the checks fail after a bump.
 */
import { $, CargoToml, semver } from "automation";

const rootDirPath = $.path(import.meta.dirname!).parentOrThrow();
const cargoToml = new CargoToml(rootDirPath.join("Cargo.toml"));
const currentTag = getRubyfmtCargoTomlTag(cargoToml.text());

$.logStep("Getting latest version...");
const latestTag = await getLatestRubyfmtTag();
const currentVersion = semver.parse(stripV(currentTag));
const latestVersion = semver.parse(stripV(latestTag));
if (semver.compare(currentVersion, latestVersion) >= 0) {
  $.log("No new update found. Exiting.");
  Deno.exit(0);
}

$.log(`Found new version: ${currentTag} -> ${latestTag}`);
$.logStep("Updating Cargo.toml...");
const isPatchBump = currentVersion.major === latestVersion.major && currentVersion.minor === latestVersion.minor;
cargoToml.replaceAll(`tag = "${currentTag}"`, `tag = "${latestTag}"`);
// the plugin reads Prism's diagnostics through ruby-prism-sys, which has to be
// the version rubyfmt uses, since two copies of Prism's C code can't be linked
const prismVersion = await getRubyfmtPrismVersion(latestTag);
const currentPrismVersion = getCargoTomlPrismSysVersion(cargoToml.text());
if (currentPrismVersion !== prismVersion) {
  $.log(`Updating ruby-prism-sys: ${currentPrismVersion} -> ${prismVersion}`);
  cargoToml.replaceAll(`ruby-prism-sys = "${currentPrismVersion}"`, `ruby-prism-sys = "${prismVersion}"`);
}
// rubyfmt is a git dependency, so cargo has to resolve it at the new tag
await $`cargo update -p rubyfmt`;

// a failing check is left for the maintenance automation to fix, and it also
// reviews every minor bump for new or changed options, so this only reports.
$.logStep("Running checks (test + clippy + wasm build)...");
const checks = await runChecks();
const summary = `Updated rubyfmt ${currentTag} -> ${latestTag} (${isPatchBump ? "patch" : "minor"}).`;
if (!checks.passed) {
  $.log(checks.output);
  $.logError("Error", `${summary} Checks failed.`);
  Deno.exit(1);
}
$.log(`${summary} Checks passed.`);

// the checks a release has to pass. clippy denies warnings like CI does, and
// the wasm release build is included because that is what actually ships.
// `inheritPiped` + `captureCombined` streams the output live while also
// capturing it for the summary at the end.
async function runChecks(): Promise<{ passed: boolean; output: string }> {
  const results = [];
  for (const command of checkCommands()) {
    results.push(await capture(command()));
  }
  const failures = results.filter((r) => r.code !== 0);
  return {
    passed: failures.length === 0,
    output: failures.map((r) => r.combined).join("\n\n"),
  };
}

function capture(command: ReturnType<typeof $>) {
  return command
    .stdout("inheritPiped")
    .stderr("inheritPiped")
    .captureCombined()
    .noThrow();
}

// a function (not a top-level const) so it is hoisted -- `runChecks` is called
// from top-level code above before a const declared here would be initialized.
function checkCommands() {
  return [
    () => $`cargo test`,
    () => $`cargo clippy --all-targets --all-features -- -D warnings`,
    () => $`cargo build --target wasm32-unknown-unknown --features wasm --release`,
  ];
}

function getRubyfmtCargoTomlTag(text: string) {
  const match = text.match(/^rubyfmt = \{ git = "https:\/\/github\.com\/fables-tales\/rubyfmt", tag = "([^"]+)"/m);
  const tag = match?.[1];
  if (tag == null) {
    throw new Error("Could not find the rubyfmt tag in Cargo.toml.");
  }
  $.logLight("Found rubyfmt tag in Cargo.toml:", tag);
  return tag;
}

function getCargoTomlPrismSysVersion(text: string) {
  const version = text.match(/^ruby-prism-sys = "([^"]+)"/m)?.[1];
  if (version == null) {
    throw new Error("Could not find ruby-prism-sys in Cargo.toml.");
  }
  return version;
}

// the crates.io `rubyfmt` crate is a placeholder, so rubyfmt's GitHub releases
// are the source of truth. Every merge to its trunk is published as a
// prerelease (ex. `v0.14.2-53`), which `releases/latest` skips
async function getLatestRubyfmtTag() {
  const data = await $.request("https://api.github.com/repos/fables-tales/rubyfmt/releases/latest")
    .header(getGitHubHeaders())
    .json<{ tag_name?: string }>();
  const tag = data.tag_name;
  if (tag == null || semver.tryParse(stripV(tag)) == null) {
    throw new Error(`Could not find the latest release of rubyfmt: ${JSON.stringify(data)}`);
  }
  $.logLight("Latest rubyfmt release:", tag);
  return tag;
}

async function getRubyfmtPrismVersion(tag: string) {
  const text = await $.request(
    `https://raw.githubusercontent.com/fables-tales/rubyfmt/${tag}/librubyfmt/Cargo.toml`,
  ).text();
  const version = text.match(/^ruby-prism\s*=\s*"([^"]+)"/m)?.[1];
  if (version == null) {
    throw new Error(`Could not find the ruby-prism version in rubyfmt ${tag}.`);
  }
  $.logLight(`rubyfmt ${tag} uses ruby-prism:`, version);
  return version;
}

function stripV(tag: string) {
  return tag.replace(/^v/, "");
}

// authenticates the requests to GitHub when there's a token, since
// unauthenticated ones get rate limited on the runners' shared IPs
function getGitHubHeaders(): Record<string, string> {
  const token = Deno.env.get("GITHUB_TOKEN");
  return token ? { authorization: `Bearer ${token}` } : {};
}
