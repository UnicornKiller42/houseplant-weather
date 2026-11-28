import init, { forecast } from "./pkg/houseplant_weather.js";

const form = document.querySelector("#ask");
const input = document.querySelector("#plant");
const face = document.querySelector("#face");
const report = document.querySelector("#report");

const ready = init();

form.addEventListener("submit", (event) => {
  event.preventDefault();
  showForecast(input.value);
});

async function showForecast(name) {
  let result;
  try {
    await ready;
    result = JSON.parse(forecast(name));
  } catch {
    showMessage("The forecast could not be loaded.");
    return;
  }

  if (!result.ok) {
    showMessage(result.message);
    return;
  }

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

  report.hidden = false;
  report.replaceChildren(nameLine, todayMood, todayLine, heading, list);
}

function showMessage(message) {
  face.hidden = true;
  const paragraph = document.createElement("p");
  paragraph.className = "message";
  paragraph.textContent = message;
  report.hidden = false;
  report.replaceChildren(paragraph);
}
