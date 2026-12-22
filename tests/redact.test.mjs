import { test } from "node:test";
import assert from "node:assert/strict";
import { redactContacts } from "../src/redact.ts";

for(const value of ["name+test@example.org", "+92 300 1234567", "(202) 555-0123",
    "192.168.2.1", "2001:db8::1", "::1", "sk-test-abc12345", "ghp_12345678"]) {
  test("Mask "+value,()=>assert.equal(redactContacts(value),"[REDACTED]"));
}
test("Mask structured credentials and preserve ordinary fields",()=>{
  assert.equal(redactContacts('{"api_key":"abc123","status":200}'),'{"api_key":"[REDACTED]","status":200}');
  assert.equal(redactContacts("Authorization: Bearer abc.xyz"),"Authorization: Bearer [REDACTED]");
  assert.equal(redactContacts("X-API-Key: example"),"X-API-Key: [REDACTED]");
  assert.equal(redactContacts("Order 123 at 13:00:00"),"Order 123 at 13:00:00");
});
