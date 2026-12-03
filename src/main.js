import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import "./style.css";

const folderList = document.querySelector("#folder-list");
const folderEmpty = document.querySelector("#folder-empty");
const addFolderButton = document.querySelector("#add-folder");
const searchForm = document.querySelector("#search-form");
const queryInput = document.querySelector("#query");
const status = document.querySelector("#status");
const results = document.querySelector("#results");

function showError(error) {
  status.textContent = error instanceof Error ? error.message : String(error);
  status.classList.add("status-error");
}

function renderFolders(folders) {
  folderList.replaceChildren();
  folderEmpty.hidden = folders.length > 0;

  for (const folder of folders) {
    const item = document.createElement("li");
    item.className = "folder-item";

    const path = document.createElement("span");
    path.className = "folder-path";
    path.textContent = folder;
    path.title = folder;

    const removeButton = document.createElement("button");
    removeButton.className = "icon-button";
    removeButton.type = "button";
    removeButton.textContent = "Remove";
    removeButton.setAttribute("aria-label", `Remove ${folder}`);
    removeButton.addEventListener("click", async () => {
      try {
        const updatedFolders = await invoke("remove_index_folder", { path: folder });
        renderFolders(updatedFolders);
      } catch (error) {
        showError(error);
      }
    });

    item.append(path, removeButton);
    folderList.append(item);
  }
}

function renderResults(items) {
  results.replaceChildren();
  for (const result of items) {
    const item = document.createElement("li");
    item.className = "result-item";

    const name = document.createElement("strong");
    name.textContent = result.name;
    const path = document.createElement("span");
    path.textContent = result.path;

    item.append(name, path);
    results.append(item);
  }
}

addFolderButton.addEventListener("click", async () => {
  status.textContent = "";
  status.classList.remove("status-error");
  try {
    const selected = await open({
      directory: true,
      multiple: false,
      title: "Choose a folder to search",
    });
    if (!selected) return;
    renderFolders(await invoke("add_index_folder", { path: selected }));
  } catch (error) {
    showError(error);
  }
});

searchForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  status.textContent = "";
  status.classList.remove("status-error");
  results.replaceChildren();

  const query = queryInput.value.trim();
  if (!query) {
    status.textContent = "Enter a filename or keyword to search.";
    queryInput.focus();
    return;
  }

  status.textContent = "Searching selected folders...";
  try {
    const matches = await invoke("search_files", { query });
    renderResults(matches);
    status.textContent = matches.length
      ? `${matches.length} result${matches.length === 1 ? "" : "s"} found.`
      : "No matching filenames found.";
  } catch (error) {
    showError(error);
  }
});

try {
  renderFolders(await invoke("get_index_folders"));
} catch (error) {
  showError(error);
}
