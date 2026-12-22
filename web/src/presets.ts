export interface Preset {
  id: string;
  label: string;
  source: string;
}

export const PRESETS: Preset[] = [
  {
    id: "license-key-check",
    label: "License Key Check",
    source: `function checkLicense(partA, partB, partC, partD) {
  let checksum = partA * 7 + partB * 5 + partC * 3 + partD;
  if (checksum % 11 === 0) {
    return true;
  } else {
    return false;
  }
}

let validOne = checkLicense(11, 0, 0, 0);
let validTwo = checkLicense(3, 1, 4, 1);
print(validOne);
print(validTwo);
`,
  },
  {
    id: "fibonacci-and-loops",
    label: "Fibonacci & Loops",
    source: `function fibonacci(n) {
  let a = 0;
  let b = 1;
  for (let i = 0; i < n; i++) {
    let next = a + b;
    a = b;
    b = next;
  }
  return a;
}

let result = fibonacci(10);
print(result);
`,
  },
  {
    id: "string-validation",
    label: "String Validation",
    source: `function isAllowedRole(role) {
  if (role === "admin" || role === "editor" || role === "viewer") {
    return true;
  } else {
    return false;
  }
}

let roleOne = isAllowedRole("admin");
let roleTwo = isAllowedRole("guest");
print(roleOne);
print(roleTwo);
`,
  },
];
