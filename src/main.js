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
const agentState = document.querySelector("#agent-state");
const agentTimeline = document.querySelector("#agent-timeline");
const approvalContainer = document.querySelector("#approval-container");
const goalForm = document.querySelector("#goal-form");
const goalInput = document.querySelector("#goal-input");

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

function updateAgentUI(state, timeline) {
  const stateName = typeof state === "string"
    ? state
    : state?.Error
      ? `Error: ${state.Error}`
      : "Idle";
  agentState.textContent = stateName;
  agentState.className = `agent-state-badge ${stateName.toLowerCase().split(":")[0]}`;

  if (timeline.length === 0) {
    agentTimeline.innerHTML = '<p class="empty-note">No active agent session.</p>';
    return;
  }

  agentTimeline.innerHTML = "";
  timeline.forEach((step, index) => {
    const item = document.createElement("div");
    item.className = `timeline-item timeline-item-${step.status.toLowerCase()}`;

    const number = document.createElement("span");
    number.className = "timeline-step-number";
    number.textContent = `${index + 1}.`;

    const content = document.createElement("div");
    content.className = "timeline-step-content";

    const description = document.createElement("span");
    description.className = "timeline-step-description";
    description.textContent = step.description;

    const stepStatus = document.createElement("span");
    stepStatus.className = "timeline-step-status";
    stepStatus.textContent = step.status;
    content.append(description, stepStatus);

    const progressContainer = document.createElement("div");
    progressContainer.className = "timeline-progress-container";
    const progressBar = document.createElement("div");
    progressBar.className = "timeline-progress-bar";
    progressBar.style.width = `${Math.max(0, Math.min(100, step.progress))}%`;
    progressContainer.append(progressBar);

    item.append(number, content, progressContainer);
    if (step.action) {
      const actionDetails = document.createElement("div");
      actionDetails.className = "timeline-action-details";
      actionDetails.textContent = `Action: ${JSON.stringify(step.action)}`;
      item.append(actionDetails);
    }
    agentTimeline.appendChild(item);
  });
}

function renderApprovals(requests) {
  approvalContainer.innerHTML = "";
  if (!requests || requests.length === 0) {
    approvalContainer.innerHTML = '<p class="empty-note">No pending requests.</p>';
    return;
  }

  requests.forEach((req, index) => {
    const card = document.createElement("div");
    card.className = "approval-card";

    card.innerHTML = `
      <h4>Request #${index + 1}: ${req.tool_id}</h4>
      <p>${req.description}</p>
      <div class="approval-actions">
        <button class="btn-approve" data-id="${req.tool_id}" data-action="approve">Approve</button>
        <button class="btn-deny" data-id="${req.tool_id}" data-action="deny">Deny</button>
      </div>
    `;

    approvalContainer.appendChild(card);

    card.querySelector(".btn-approve").addEventListener("click", async () => {
      try {
        await invoke("handle_approval", { approved: true });
        renderApprovals([]);
      } catch (error) {
        showError(error);
      }
    });

    card.querySelector(".btn-deny").addEventListener("click", async () => {
      try {
        await invoke("handle_approval", { approved: false });
        renderApprovals([]);
      } catch (error) {
        showError(error);
      }
    });
  });
}

// Example of how to call this from an agent loop or request
// This would be called by a listener or periodically
async function pollApprovals() {
  try {
    const timeline = await invoke("get_timeline");
    updateAgentUI("Executing", timeline);
  } catch (error) {
    console.debug("Agent timeline unavailable:", error);
  }
}

goalForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  const goal = goalInput.value.trim();
  if (!goal) {
    goalInput.focus();
    return;
  }

  try {
    agentState.textContent = "Planning";
    const result = await invoke("start_goal", { goal });
    status.textContent = result;
    await pollApprovals();
  } catch (error) {
    showError(error);
  }
});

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
