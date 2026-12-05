#!/usr/bin/env node
"use strict";
// Exact-count AST regression guard. This is not a sandbox or full taint analysis.
const fs = require("node:fs");
const path = require("node:path");
const ts = require("typescript");
const ROOT = process.env.LOCO_OPERATION_SCAN_ROOT || path.resolve(__dirname, "..");
const SOURCE_ROOT = path.join(ROOT, "src");
const inventoryPath = path.join(ROOT, "docs/security/TYPESCRIPT_PRIVILEGED_OPERATION_INVENTORY.md");
const baselinePath = process.env.LOCO_OPERATION_BASELINE_PATH || path.join(__dirname, "privileged-operations-baseline.json");
const bannedModules = new Set(["fs","node:fs","fs/promises","node:fs/promises","child_process","node:child_process","worker_threads","node:worker_threads"]);
const fsMethods = new Set(["readFile","readFileSync","writeFile","writeFileSync","appendFile","appendFileSync","truncate","truncateSync","unlink","unlinkSync","rename","renameSync","copyFile","copyFileSync","mkdir","mkdirSync","rm","rmSync","rmdir","rmdirSync","readdir","readdirSync","stat","statSync","lstat","lstatSync","realpath","realpathSync","open","openSync","createReadStream","createWriteStream"]);
const processMethods = new Set(["exec","execSync","execFile","execFileSync","spawn","spawnSync","fork"]);
const actual = new Map();
function add(file,kind,operation){const key=[file,kind,operation].join("|");actual.set(key,(actual.get(key)||0)+1);}
function getString(node){return node&&ts.isStringLiteral(node)?node.text:undefined;}
function scanFile(file){
 const text=fs.readFileSync(file,"utf8");
 const source=ts.createSourceFile(file,text,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);
 const rel=path.relative(ROOT,file).split(path.sep).join("/");
 const namespaces=new Map(), named=new Map(), aliases=new Map();
 function visit(node){
  if(ts.isImportDeclaration(node)){
   const spec=getString(node.moduleSpecifier);
   if(spec&&bannedModules.has(spec)){
    add(rel,"import",spec);
    const kind=/child_process|worker_threads/.test(spec)?"process":"fs";
    const bindings=node.importClause&&node.importClause.namedBindings;
    if(bindings&&ts.isNamespaceImport(bindings)) namespaces.set(bindings.name.text,kind);
    else if(bindings&&ts.isNamedImports(bindings)) for(const el of bindings.elements) named.set(el.name.text,{kind,imported:(el.propertyName||el.name).text});
   }
  }
  if(ts.isVariableDeclaration(node)&&ts.isIdentifier(node.name)&&node.initializer){
   const init=node.initializer;
   if(ts.isIdentifier(init)&&namespaces.has(init.text)) aliases.set(node.name.text,namespaces.get(init.text));
   else if(ts.isPropertyAccessExpression(init)){
    const owner=init.expression.getText(source), method=init.name.text;
    if((namespaces.get(owner)==="fs"&&fsMethods.has(method))||(namespaces.get(owner)==="process"&&processMethods.has(method))) aliases.set(node.name.text,namespaces.get(owner));
   }
  }
  if(ts.isCallExpression(node)){
   const expr=node.expression;
   if(ts.isPropertyAccessExpression(expr)){
    const owner=expr.expression.getText(source), method=expr.name.text;
    const kind=namespaces.get(owner)||aliases.get(owner);
    const vscodeFs=owner==="vscode.workspace.fs"||owner.endsWith(".workspace.fs")||owner==="workspace.fs";
    if((vscodeFs&&fsMethods.has(method))||(kind==="fs"&&fsMethods.has(method))||(kind==="process"&&processMethods.has(method))) add(rel,"call",owner+"."+method);
   } else if(ts.isIdentifier(expr)){
    const imp=named.get(expr.text), alias=aliases.get(expr.text);
    if(imp&&imp.kind==="process"&&processMethods.has(imp.imported)) add(rel,"call",imp.imported);
    else if(alias==="process"||(imp&&imp.kind==="fs")) add(rel,"call",expr.text);
   }
  }
  ts.forEachChild(node,visit);
 }
 visit(source);
}
function stop(message){console.error(message);process.exit(1);}
if(!fs.existsSync(inventoryPath)) stop("Missing privileged-operation inventory.");
if(!fs.existsSync(baselinePath)) stop("Missing reviewed privileged-operation baseline.");
let baseline;
try{baseline=JSON.parse(fs.readFileSync(baselinePath,"utf8"));}catch(e){stop("Invalid baseline JSON: "+e.message);}
if(!baseline||baseline.version!==1||!Array.isArray(baseline.entries)) stop("Unsupported baseline schema.");
const expected=new Map();
for(const entry of baseline.entries){
 if(!entry||typeof entry.file!=="string"||!["import","call"].includes(entry.kind)||typeof entry.operation!=="string"||!Number.isSafeInteger(entry.count)||entry.count<1||typeof entry.reason!=="string"||!entry.reason.trim()) stop("Invalid baseline entry; require file, kind, operation, positive count and reason.");
 const key=[entry.file,entry.kind,entry.operation].join("|");
 if(expected.has(key)) stop("Duplicate baseline entry: "+key);
 expected.set(key,entry.count);
}
function walk(dir){for(const ent of fs.readdirSync(dir,{withFileTypes:true})){const full=path.join(dir,ent.name);if(ent.isDirectory())walk(full);else if(ent.isFile()&&/\.(ts|tsx|mts|cts)$/.test(full)&&!full.endsWith(".d.ts"))scanFile(full);}}
walk(SOURCE_ROOT);
let errors=0;
for(const [key,count] of actual){if(!expected.has(key)){console.error("Unreviewed privileged operation: "+key+" (observed "+count+")");errors++;}else if(expected.get(key)!==count){console.error("Privileged operation count changed: "+key+" (expected "+expected.get(key)+", observed "+count+")");errors++;}}
for(const [key,count] of expected)if(!actual.has(key)){console.error("Stale baseline entry: "+key+" (expected "+count+", observed 0)");errors++;}
if(errors){console.error(errors+" privileged-operation baseline mismatch(es). Review source and baseline together.");process.exit(1);}
console.log("TypeScript privileged-operation baseline passed ("+actual.size+" exact call/import groups).");
