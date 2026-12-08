// Independent bounded declaration compatibility model; not binary ABI evidence.
// Three symbols; absent or one of eight convention/parameter/result triples.
// Run: node formal/abi-declaration-oracle.mjs
function abiAudit(){
 const signatures=[null,...["c","system"].flatMap(c=>["-","i64"].flatMap(p=>["void","i32"].map(r=>[c,p,r])))];const maps=[];for(const a of signatures)for(const b of signatures)for(const c of signatures)maps.push([a,b,c]);
 let cases=0,compatible=0,mutants={ignoreConvention:0,ignoreParameters:0,ignoreResult:0,allowRemoval:0,rejectAddition:0};
 const equal=(a,b)=>a!==null&&b!==null&&a.every((v,i)=>v===b[i]);
 for(const old of maps)for(const next of maps){
 const expected=old.every((s,i)=>s===null||equal(s,next[i]));
 const oldFacts=new Set(old.flatMap((s,i)=>s===null?[]:[JSON.stringify([i,...s])]));
 const newFacts=new Set(next.flatMap((s,i)=>s===null?[]:[JSON.stringify([i,...s])]));
 const oracle=[...oldFacts].every(x=>newFacts.has(x));if(expected!==oracle)throw Error("declaration mismatch");
 if(expected)compatible++;
 for(const [key,ignore] of [["ignoreConvention",0],["ignoreParameters",1],["ignoreResult",2]])if(old.every((s,i)=>s===null||(next[i]!==null&&s.every((v,j)=>j===ignore||v===next[i][j])))!==oracle)mutants[key]++;
 if(old.every((s,i)=>s===null||next[i]===null||equal(s,next[i]))!==oracle)mutants.allowRemoval++;
 if((expected&&next.every((s,i)=>s===null||old[i]!==null))!==oracle)mutants.rejectAddition++;
 cases++;
 }
 if(Object.values(mutants).some(x=>!x))throw Error("mutant survived");
 return {cases,compatible,incompatible:cases-compatible,mutants};
}
console.log(JSON.stringify(abiAudit()));
