import init, { recall, remember, water } from "./pkg/houseplant_weather.js";

const form = document.querySelector("#ask");
const input = document.querySelector("#plant");
const face = document.querySelector("#face");
const report = document.querySelector("#report");

const ready = init();
let splashToken = 0;

form.addEventListener("submit", (event) => {
  event.preventDefault();
  showForecast(input.value);
});

for (const button of document.querySelectorAll(".example")) {
  button.addEventListener("click", () => {
    input.value = button.dataset.plant;
    showForecast(button.dataset.plant);
  });
}

restoreLastPlant();

async function restoreLastPlant() {
  let result;
  try {
    await ready;
    const saved = recall();
    if (!saved) {
      return;
    }
    result = JSON.parse(saved);
  } catch {
    return;
  }

  if (!result.ok) {
    return;
  }

  input.value = result.plant;
  showReady(result);
}

async function showForecast(name) {
  let result;
  try {
    await ready;
    result = JSON.parse(remember(name));
  } catch {
    showMessage("The forecast could not be loaded.");
    return;
  }

  if (!result.ok) {
    showMessage(result.message);
    return;
  }

  showReady(result);
}

function showReady(result) {
  splashToken += 1;
  const today = result.days[0];
  face.dataset.mood = today.mood;
  face.hidden = false;

  const nameLine = document.createElement("p");
  nameLine.className = "plant-name";
  nameLine.textContent = result.plant;

  const todayMood = document.createElement("p");
  todayMood.className = "today-mood";
  todayMood.textContent = `Today, ${today.mood}`;

  const todayLine = document.createElement("p");
  todayLine.className = "today-line";
  todayLine.textContent = today.line;

  const heading = document.createElement("h2");
  heading.textContent = "The next few days";

  const list = document.createElement("ul");
  list.className = "days";
  for (const day of result.days.slice(1)) {
    const item = document.createElement("li");
    const when = document.createElement("span");
    when.className = "when";
    when.textContent = `${day.label}, ${day.mood}`;
    const line = document.createElement("span");
    line.className = "line";
    line.textContent = day.line;
    item.append(when, line);
    list.append(item);
  }

  const waterButton = document.createElement("button");
  waterButton.type = "button";
  waterButton.className = "water";
  waterButton.textContent = "Water it";
  let mood = today.mood;
  waterButton.addEventListener("click", () => {
    const poured = JSON.parse(water(mood));
    mood = poured.mood;
    todayMood.textContent = `Today, ${poured.mood}`;

    let note = report.querySelector(".water-note");
    if (!note) {
      note = document.createElement("p");
      note.className = "water-note";
      todayLine.insertAdjacentElement("afterend", note);
    }
    note.textContent = poured.line;
    playSplash(poured.mood);
  });

  report.hidden = false;
  report.replaceChildren(nameLine, todayMood, todayLine, heading, list, waterButton);
}

function playSplash(mood) {
  const reduceMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (reduceMotion) {
    face.dataset.mood = mood;
    return;
  }

  const token = ++splashToken;
  face.dataset.mood = "splash";
  window.setTimeout(() => {
    if (token === splashToken) {
      face.dataset.mood = mood;
    }
  }, 1000);
}

function showMessage(message) {
  splashToken += 1;
  face.hidden = true;
  const paragraph = document.createElement("p");
  paragraph.className = "message";
  paragraph.textContent = message;
  report.hidden = false;
  report.replaceChildren(paragraph);
}
