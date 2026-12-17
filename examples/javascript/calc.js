/** @param {number} n @returns {number} */
export function score(n) {
  let sum = 0;
  for (let k=0;k<200;k++) sum += (n+k) % 7;
  return sum;
}
