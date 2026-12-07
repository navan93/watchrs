const watch = document.querySelector("#watch");
const skins = document.querySelector("#skinselect");

function setSkin() {
  watch.dataset.skin = skins.querySelector(":checked").value;
}
skins.addEventListener("change", setSkin);
setSkin();

const status = document.querySelector("#status");

try {
  const { default: initWasm } = await import("./pkg/watchrs_sim.js");
  await initWasm(); // Runs the Rust main.
  status.textContent = "Red backlight blinky · LCD and buttons are not simulated.";
} catch (error) {
  status.textContent = "Could not load the simulator. Build the WASM package and serve sim/ over HTTP.";
  console.error(error);
}
