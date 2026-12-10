// Paste as the `input` of a pencil `execute` call on file:///Users/patrickdorival/Documents/email-client.pen
// after running scripts/spec-check.sh (which writes email-client-manifest.txt next to the .pen).
// Prints one line: PEN-CHECK expected=N found=N missing=0 RESULT=PASS
const want=ReadAsset("email-client-manifest.txt").split("\n").map(s=>s.trim()).filter(Boolean)
const have=new Set();Get((n,c)=>{if(c.depth===1){have.add(n.name);c.skipChildren()}})
const miss=want.filter(w=>!have.has(w))
Print("PEN-CHECK expected="+want.length+" found="+(want.length-miss.length)+" missing="+miss.length+(miss.length?" ["+miss.join(" | ")+"]":"")+" RESULT="+(miss.length?"FAIL":"PASS"))
