const categorySelect = document.querySelector("#categorySelect");
const refreshButton = document.querySelector("#refreshButton");
const statusText = document.querySelector("#statusText");
const resourceCount = document.querySelector("#resourceCount");
const resourceGrid = document.querySelector("#resourceGrid");
const cardTemplate = document.querySelector("#resourceCardTemplate");

async function fetchJson(url) {
  const response = await fetch(url);

  if (!response.ok) {
    const message = await response.text();
    throw new Error(message || `Request failed with status ${response.status}`);
  }

  return response.json();
}

function setStatus(message) {
  statusText.textContent = message;
}

function renderResources(resources) {
  resourceGrid.replaceChildren();
  resourceCount.textContent = `${resources.length} item${resources.length === 1 ? "" : "s"}`;

  if (resources.length === 0) {
    const emptyState = document.createElement("div");
    emptyState.className = "empty-state";
    emptyState.textContent = "No resources match the current filter.";
    resourceGrid.append(emptyState);
    return;
  }

  const fragment = document.createDocumentFragment();

  resources.forEach((resource, index) => {
    const node = cardTemplate.content.cloneNode(true);
    const card = node.querySelector(".resource-card");
    const badge = node.querySelector(".category-badge");
    const title = node.querySelector("h3");
    const url = node.querySelector(".resource-url");
    const links = node.querySelectorAll(".action-link");

    card.style.animationDelay = `${index * 40}ms`;
    badge.textContent = resource.category;
    title.textContent = resource.title;
    url.textContent = resource.url;
    links[0].href = resource.url;
    links[1].href = resource.url;

    fragment.append(node);
  });

  resourceGrid.append(fragment);
}

async function loadCategories() {
  const categories = await fetchJson("/api/categories");
  const selectedValue = categorySelect.value;

  categorySelect.replaceChildren(new Option("All categories", ""));
  categories.forEach((category) => {
    categorySelect.add(new Option(category, category));
  });

  categorySelect.value = categories.includes(selectedValue) ? selectedValue : "";
}

async function loadResources() {
  const category = categorySelect.value;
  const query = category ? `?category=${encodeURIComponent(category)}` : "";
  const resources = await fetchJson(`/api/resources${query}`);

  renderResources(resources);
  setStatus(
    category
      ? `Showing resources in ${category}.`
      : "Showing resources across all categories.",
  );
}

async function refreshView() {
  setStatus("Loading resources...");
  refreshButton.disabled = true;

  try {
    await loadCategories();
    await loadResources();
  } catch (error) {
    resourceGrid.replaceChildren();
    resourceCount.textContent = "0 items";
    setStatus(error instanceof Error ? error.message : "Failed to load data.");
  } finally {
    refreshButton.disabled = false;
  }
}

categorySelect.addEventListener("change", async () => {
  try {
    setStatus("Updating results...");
    await loadResources();
  } catch (error) {
    setStatus(error instanceof Error ? error.message : "Failed to update results.");
  }
});

refreshButton.addEventListener("click", refreshView);

refreshView();
