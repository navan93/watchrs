const watch = document.querySelector("#watch");
const skins = document.querySelector("#skinselect");

function setSkin() {
  watch.dataset.skin = skins.querySelector(":checked").value;
}
skins.addEventListener("change", setSkin);
setSkin();

const status = document.querySelector("#status");

try {
  const { default: init, run_simulator } = await import("./pkg/watchrs_app.js");
  await init();

  const light = document.querySelector("#light");
  // The upstream gradient is green; route its green channel to red.
  const matrix = document.querySelector("#ledcolor feColorMatrix").values.baseVal;
  matrix[1].value = 1;
  matrix[6].value = 0;

  const watchHal = {
    setBacklight(on) {
      light.style.opacity = on ? "1" : "0";
    },
    delayMs(ms) {
      return new Promise((resolve) => setTimeout(resolve, ms));
    },
  };

  status.textContent = "Red backlight blinky · LCD and buttons are not simulated.";
  await run_simulator(watchHal);
} catch (error) {
  status.textContent = "Could not load the simulator. Build the WASM package and serve sim/ over HTTP.";
  console.error(error);
}
