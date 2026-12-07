export function initWatch() {
  const light = document.querySelector("#light");
  // The upstream gradient is green; route its green channel to red.
  const matrix = document.querySelector("#ledcolor feColorMatrix").values.baseVal;
  matrix[1].value = 1;
  matrix[6].value = 0;

  return {
    setBacklight(on) {
      light.style.opacity = on ? "1" : "0";
    },
    delayMs(ms) {
      return new Promise((resolve) => setTimeout(resolve, ms));
    },
  };
}
