// Run only the local, reviewed mock binary. ECC owns replay and receipts.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { execFileSync } = require("node:child_process");
const root = path.resolve(__dirname, "..");
const ecc = require(path.resolve(process.env.ECC_ROOT || path.join(root, "../ECC"), "scripts/lib/eval-harness"));
const work = fs.mkdtempSync(path.join(root, "target/evaluation-"));
const dir = path.join(work, "capsule");
const capsule = ecc.capsule.Capsule.create(dir, {
  harness_version: "skyvektor/1", task_family: "checkout",
});
const binary = path.join(root,"target/debug",process.platform === "win32" ? "skyvektor.exe" : "skyvektor");
const names = ["checkout", "ambiguous", "lost-reply", "unresolved"];
const store = new ecc.replay.FixtureStore(path.join(work,"fixtures"));
let runs = 0;
const tools = {
  mock_runner: {
    effect_class: "SE0", determinism: "deterministic",
    impl({name}) {
      assert(names.includes(name));
      runs++;
      const report = JSON.parse(execFileSync(binary, ["test","run","examples/"+name+".skytest.toml"],
        {cwd:root,timeout:5000,env:{SystemRoot:process.env.SystemRoot}}));
      assert.equal(report.status,"passed");
      return report;
    },
  },
};
const make = mode => ecc.replay.createReplayer(tools, {mode, store, maxEffectClass:"SE0"});
const recorder = make("record");
const replay = make("replay");
capsule.append("plan","checkout.start",{task_family:"checkout"});
for (const name of names) {
  const report = recorder.call("mock_runner",{name});
  assert.deepEqual(replay.call("mock_runner",{name}),report);
  const calls = report.steps.reduce((n,s)=>n+s.dispatches,0);
  assert.equal(calls, name==="checkout"?1:0);
  capsule.append("interaction","checkout.replay",{tool:name, status:report.status});
}
assert.equal(runs,names.length);
assert.throws(()=>replay.call("mock_runner",{name:"missing"}), {code:"tool.fixture_missing"});
ecc.capsule.writeProjection(dir);
const options = {artifact_path:binary};
const receipt = ecc.receipt.buildReceipt(dir,options);
const bundle = ecc.capsule.exportBundle(dir,path.join(work,"bundle"));
assert(ecc.receipt.verifyReceipt(receipt,bundle.dir,options).ok);
ecc.receipt.writeReceipt(receipt,path.join(bundle.dir,"receipt.json"));
console.log(JSON.stringify({runs, replays:names.length, verified:true, bundle:path.relative(root,bundle.dir)}));
