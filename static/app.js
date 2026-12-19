const tbody = document.getElementById("prescriptionsBody");
const patientsBody = document.getElementById("patientsBody");
const medicationsBody = document.getElementById("medicationsBody");
const recordCount = document.getElementById("recordCount");
const patientCount = document.getElementById("patientCount");
const medicationCount = document.getElementById("medicationCount");
const statTotal = document.getElementById("statTotal");
const statPatients = document.getElementById("statPatients");
const statMedications = document.getElementById("statMedications");

const breadcrumb = document.getElementById("breadcrumb");
const pageTitle = document.getElementById("pageTitle");
const pageSubtitle = document.getElementById("pageSubtitle");
const openModalBtn = document.getElementById("openModalBtn");
const navLinks = document.querySelectorAll(".nav-link[data-view]");
const views = {
  dashboard: document.getElementById("view-dashboard"),
  prescriptions: document.getElementById("view-prescriptions"),
  patients: document.getElementById("view-patients"),
  medications: document.getElementById("view-medications"),
  settings: document.getElementById("view-settings"),
};
const viewMeta = {
  dashboard: {
    breadcrumb: "Workspace / Dashboard",
    title: "Dashboard",
    subtitle: "A quick overview of your pharmacy workspace.",
    showNew: false,
  },
  prescriptions: {
    breadcrumb: "Workspace / Prescriptions",
    title: "Prescriptions",
    subtitle: "Register, edit and delete prescription records in one place.",
    showNew: true,
  },
  patients: {
    breadcrumb: "Workspace / Patients",
    title: "Patients",
    subtitle: "Read-only patient directory.",
    showNew: false,
  },
  medications: {
    breadcrumb: "Workspace / Medications",
    title: "Medications",
    subtitle: "Read-only medication catalog.",
    showNew: false,
  },
  settings: {
    breadcrumb: "Workspace / Settings",
    title: "Settings",
    subtitle: "System preferences.",
    showNew: false,
  },
};

const modalOverlay = document.getElementById("modalOverlay");
const modalTitle = document.getElementById("modalTitle");
const modalSubtitle = document.getElementById("modalSubtitle");
const closeModalBtn = document.getElementById("closeModalBtn");
const cancelBtn = document.getElementById("cancelBtn");
const form = document.getElementById("prescriptionForm");
const modalAlert = document.getElementById("modalAlert");
const submitBtn = document.getElementById("submitBtn");
const simulateRow = document.getElementById("simulateRow");
const toast = document.getElementById("toast");

const authActionBtn = document.getElementById("authActionBtn");
const authUserLabel = document.getElementById("authUserLabel");
const sidebarAvatar = document.getElementById("sidebarAvatar");
const sidebarUserName = document.getElementById("sidebarUserName");
const sidebarUserRole = document.getElementById("sidebarUserRole");
const sidebarUserProvider = document.getElementById("sidebarUserProvider");
const dashboardGuestCard = document.getElementById("dashboardGuestCard");
const dashboardProfileCard = document.getElementById("dashboardProfileCard");
const dashboardSignInBtn = document.getElementById("dashboardSignInBtn");
const profileAvatar = document.getElementById("profileAvatar");
const profileName = document.getElementById("profileName");
const profileEmail = document.getElementById("profileEmail");
const providerBadge = document.getElementById("providerBadge");
const roleBadge = document.getElementById("roleBadge");
const profileProviderDetail = document.getElementById("profileProviderDetail");
const profileRoleDetail = document.getElementById("profileRoleDetail");
const profileUserId = document.getElementById("profileUserId");
const profileSubject = document.getElementById("profileSubject");
const profileSignOutBtn = document.getElementById("profileSignOutBtn");
const loginOverlay = document.getElementById("loginOverlay");
const closeLoginBtn = document.getElementById("closeLoginBtn");
const loginCancelBtn = document.getElementById("loginCancelBtn");
const loginForm = document.getElementById("loginForm");
const loginAlert = document.getElementById("loginAlert");
const loginEmail = document.getElementById("loginEmail");
const loginPassword = document.getElementById("loginPassword");
const loginSubmitBtn = document.getElementById("loginSubmitBtn");
let currentUser = null;
let authToken = null;

function apiHeaders(extra = {}) {
  const headers = { ...extra };
  if (authToken) headers.Authorization = `Bearer ${authToken}`;
  if (!authToken && !currentUser) headers["x-api-key"] = "pharmacy-admin";
  return headers;
}

async function errorDetail(response) {
  const text = await response.text();
  try {
    const data = JSON.parse(text);
    return `${data.message} (${data.code}, requestId ${data.requestId})`;
  } catch {
    return text || "internal error";
  }
}

const EDIT_ICON = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 20h9" /><path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L8 18l-4 1 1-4z" /></svg>';
const DELETE_ICON = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 7h16" /><path d="M9 7V4h6v3" /><path d="M6 7l1 14h10l1-14" /></svg>';

let editingId = null;
let toastTimer;

function showToast(message) {
  toast.textContent = message;
  toast.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => {
    toast.hidden = true;
  }, 5000);
}

function escapeHtml(value) {
  return String(value ?? "")
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#039;");
}

function makeCell(value, className) {
  const td = document.createElement("td");
  td.textContent = value ?? "—";
  if (className) td.className = className;
  return td;
}

function appendEmptyRow(target, colSpan, message) {
  const tr = document.createElement("tr");
  const td = document.createElement("td");
  td.colSpan = colSpan;
  td.className = "empty";
  td.textContent = message;
  tr.appendChild(td);
  target.replaceChildren(tr);
}

function actionButton(kind, item) {
  const button = document.createElement("button");
  button.type = "button";
  button.className = kind === "edit" ? "action-btn" : "action-btn delete";
  button.title = kind === "edit" ? "Edit" : "Delete";
  button.setAttribute("aria-label", `${button.title} prescription ${item.prescription_id}`);
  button.innerHTML = kind === "edit" ? EDIT_ICON : DELETE_ICON;
  button.addEventListener("click", () => {
    if (kind === "edit") openModal(item);
    else deletePrescription(item);
  });
  return button;
}

function renderPrescriptions(prescriptions) {
  if (prescriptions.length === 0) {
    appendEmptyRow(tbody, 7, "No prescriptions found.");
  } else {
    const rows = prescriptions.map((item) => {
      const tr = document.createElement("tr");
      tr.appendChild(makeCell(item.prescription_id, "cell-id"));
      tr.appendChild(makeCell(item.patient_name));
      tr.appendChild(makeCell(item.medication_name));
      tr.appendChild(makeCell(item.directions, "directions"));
      tr.appendChild(makeCell(item.quantity));
      tr.appendChild(makeCell(item.fill_date, "cell-date"));

      const actions = document.createElement("td");
      actions.className = "actions-cell";
      actions.appendChild(actionButton("edit", item));
      actions.appendChild(actionButton("delete", item));
      tr.appendChild(actions);
      return tr;
    });
    tbody.replaceChildren(...rows);
  }

  recordCount.textContent = `${prescriptions.length} records`;
  statTotal.textContent = String(prescriptions.length);
  statPatients.textContent = String(new Set(prescriptions.map((p) => p.patient_name)).size);
  statMedications.textContent = String(new Set(prescriptions.map((p) => p.medication_name)).size);
}

async function loadPrescriptions() {
  try {
    const response = await fetch("/prescriptions", { headers: apiHeaders(), credentials: "include" });
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    renderPrescriptions(await response.json());
  } catch (error) {
    appendEmptyRow(tbody, 7, `Could not load prescriptions: ${error.message}`);
    recordCount.textContent = "0 records";
  }
}

function renderPatients(patients) {
  if (patients.length === 0) {
    appendEmptyRow(patientsBody, 6, "No patients found.");
  } else {
    const rows = patients.map((item) => {
      const tr = document.createElement("tr");
      tr.appendChild(makeCell(item.patient_id, "cell-id"));
      tr.appendChild(makeCell(item.first_name));
      tr.appendChild(makeCell(item.last_name));
      tr.appendChild(makeCell(item.date_of_birth, "cell-date"));
      tr.appendChild(makeCell(item.phone_number));
      tr.appendChild(makeCell(item.email));
      return tr;
    });
    patientsBody.replaceChildren(...rows);
  }
  patientCount.textContent = `${patients.length} patients`;
}

async function loadPatients() {
  try {
    const response = await fetch("/patients", { headers: apiHeaders(), credentials: "include" });
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    renderPatients(await response.json());
  } catch (error) {
    appendEmptyRow(patientsBody, 6, `Could not load patients: ${error.message}`);
    patientCount.textContent = "0 patients";
  }
}

function renderMedications(medications) {
  if (medications.length === 0) {
    appendEmptyRow(medicationsBody, 6, "No medications found.");
  } else {
    const rows = medications.map((item) => {
      const tr = document.createElement("tr");
      tr.appendChild(makeCell(item.medication_id, "cell-id"));
      tr.appendChild(makeCell(item.generic_name));
      tr.appendChild(makeCell(item.brand_name));
      tr.appendChild(makeCell(item.strength));
      tr.appendChild(makeCell(item.dosage_form));
      tr.appendChild(makeCell(item.drug_class));
      return tr;
    });
    medicationsBody.replaceChildren(...rows);
  }
  medicationCount.textContent = `${medications.length} medications`;
}

async function loadMedications() {
  try {
    const response = await fetch("/medications", { headers: apiHeaders(), credentials: "include" });
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    renderMedications(await response.json());
  } catch (error) {
    appendEmptyRow(medicationsBody, 6, `Could not load medications: ${error.message}`);
    medicationCount.textContent = "0 medications";
  }
}

function setView(name) {
  for (const [key, element] of Object.entries(views)) {
    element.hidden = key !== name;
  }

  navLinks.forEach((link) => {
    const active = link.dataset.view === name;
    link.classList.toggle("active", active);
    if (active) link.setAttribute("aria-current", "page");
    else link.removeAttribute("aria-current");
  });

  const meta = viewMeta[name];
  breadcrumb.textContent = meta.breadcrumb;
  pageTitle.textContent = meta.title;
  pageSubtitle.textContent = meta.subtitle;
  openModalBtn.hidden = !meta.showNew;

  if (name === "prescriptions") loadPrescriptions();
  if (name === "patients") loadPatients();
  if (name === "medications") loadMedications();
}

function hideModalAlert() {
  modalAlert.hidden = true;
  modalAlert.textContent = "";
}

function showModalAlert(message) {
  modalAlert.textContent = message;
  modalAlert.hidden = false;
}

function setValue(id, value) {
  document.getElementById(id).value = value ?? "";
}

function openModal(prescription = null) {
  editingId = prescription ? prescription.prescription_id : null;
  form.reset();
  hideModalAlert();

  const isEdit = editingId !== null;
  modalTitle.textContent = isEdit ? "Edit Prescription" : "New Prescription";
  modalSubtitle.textContent = isEdit
    ? `Update the details of prescription #${editingId}.`
    : "Fill in the details to register a new prescription.";
  submitBtn.textContent = isEdit ? "Save Changes" : "Create Prescription";
  simulateRow.hidden = isEdit;
  document.getElementById("patientId").disabled = isEdit;
  document.getElementById("medicationId").disabled = isEdit;

  if (isEdit) {
    setValue("patientId", prescription.patient_id);
    setValue("medicationId", prescription.medication_id);
    setValue("directions", prescription.directions);
    setValue("quantity", prescription.quantity);
    setValue("fillDate", prescription.fill_date);
    setValue("prescriberId", prescription.prescriber_id);
    setValue("pharmacyId", prescription.pharmacy_id);
    setValue("daysSupply", prescription.days_supply);
    setValue("refillsRemaining", prescription.refills_remaining);
  }

  modalOverlay.hidden = false;
  setTimeout(() => {
    document.getElementById(isEdit ? "directions" : "patientId").focus();
  }, 0);
}

function closeModal() {
  modalOverlay.hidden = true;
  editingId = null;
  hideModalAlert();
}

function valueOrNull(id) {
  const value = document.getElementById(id).value.trim();
  return value === "" ? null : value;
}

function numberOrNull(id) {
  const value = valueOrNull(id);
  return value === null ? null : Number(value);
}

async function submitForm(event) {
  event.preventDefault();
  hideModalAlert();

  const isEdit = editingId !== null;
  const payload = {
    directions: valueOrNull("directions"),
    quantity: numberOrNull("quantity"),
    prescriber_id: numberOrNull("prescriberId"),
    pharmacy_id: numberOrNull("pharmacyId"),
    fill_date: valueOrNull("fillDate"),
    days_supply: numberOrNull("daysSupply"),
    refills_remaining: numberOrNull("refillsRemaining"),
  };

  if (!isEdit) {
    payload.patient_id = Number(document.getElementById("patientId").value);
    payload.medication_id = Number(document.getElementById("medicationId").value);

    if (!payload.patient_id || !payload.medication_id) {
      showModalAlert("Patient ID and Medication ID are required.");
      return;
    }
  }

  const simulate = !isEdit && document.getElementById("simulateError").checked;
  const url = isEdit
    ? `/prescriptions/${editingId}`
    : simulate
      ? "/prescriptions?simulate_error=true"
      : "/prescriptions";
  const method = isEdit ? "PUT" : "POST";

  submitBtn.disabled = true;
  submitBtn.textContent = "Saving…";

  try {
    const response = await fetch(url, {
      method,
      headers: apiHeaders({ "Content-Type": "application/json" }),
      credentials: "include",
      body: JSON.stringify(payload),
    });

    if (response.ok) {
      closeModal();
      await loadPrescriptions();
      showToast(
        isEdit
          ? "Prescription updated successfully"
          : "Prescription created successfully",
      );
      return;
    }

    const detail = await errorDetail(response);

    if (response.status === 500) {
      showModalAlert(`The operation failed or was rolled back (HTTP 500). ${detail}`);
      return;
    }

    const action = isEdit ? "update" : "create";
    showModalAlert(`Could not ${action} the prescription (HTTP ${response.status}). ${detail}`);
  } catch (error) {
    showModalAlert(`Could not connect to the server: ${error.message}`);
  } finally {
    submitBtn.disabled = false;
    submitBtn.textContent = isEdit ? "Save Changes" : "Create Prescription";
  }
}

async function deletePrescription(item) {
  if (!confirm(`Delete prescription #${item.prescription_id}?`)) return;

  try {
    const response = await fetch(`/prescriptions/${item.prescription_id}`, {
      method: "DELETE",
      headers: apiHeaders(),
      credentials: "include",
    });
    if (response.ok) {
      await loadPrescriptions();
      showToast("Prescription deleted successfully");
      return;
    }
    const detail = await errorDetail(response);
    window.alert(`Could not delete the prescription (HTTP ${response.status}). ${detail}`);
  } catch (error) {
    window.alert(`Could not connect to the server: ${error.message}`);
  }
}

navLinks.forEach((link) => {
  link.addEventListener("click", (event) => {
    event.preventDefault();
    setView(link.dataset.view);
  });
});

openModalBtn.addEventListener("click", () => openModal());
closeModalBtn.addEventListener("click", closeModal);
cancelBtn.addEventListener("click", closeModal);
form.addEventListener("submit", submitForm);

modalOverlay.addEventListener("click", (event) => {
  if (event.target === modalOverlay) closeModal();
});

document.addEventListener("keydown", (event) => {
  if (event.key !== "Escape") return;
  if (!loginOverlay.hidden) closeLogin();
  else if (!modalOverlay.hidden) closeModal();
});

function showLoginAlert(message) {
  loginAlert.textContent = message;
  loginAlert.hidden = false;
}

function hideLoginAlert() {
  loginAlert.hidden = true;
  loginAlert.textContent = "";
}

function openLogin() {
  hideLoginAlert();
  loginForm.reset();
  loginOverlay.hidden = false;
  setTimeout(() => loginEmail.focus(), 0);
}

function closeLogin() {
  loginOverlay.hidden = true;
  hideLoginAlert();
}

function displayName(user) {
  return user.name || user.email || user.provider_subject || "User";
}

function providerLabel(provider) {
  switch (String(provider || "").toLowerCase()) {
    case "google":
      return "Google OIDC";
    case "github":
      return "GitHub OAuth";
    case "auth0":
      return "Auth0";
    case "local":
      return "Local JWT";
    case "api_key":
      return "API Key";
    default:
      return provider || "Unknown provider";
  }
}

function roleLabel(role) {
  if (role === "read_only") return "Read only";
  return role || "user";
}

function initials(name) {
  return String(name || "Guest User")
    .trim()
    .split(/\s+/)
    .slice(0, 2)
    .map((part) => part[0] || "")
    .join("")
    .toUpperCase() || "GU";
}

function roleClass(role) {
  return String(role || "user").toLowerCase().replace(/[^a-z0-9_-]/g, "");
}

function setAvatar(element, name, avatarUrl) {
  element.replaceChildren();
  if (avatarUrl) {
    const image = document.createElement("img");
    image.src = avatarUrl;
    image.alt = "";
    image.referrerPolicy = "no-referrer";
    image.onerror = () => {
      const fallback = document.createElement("span");
      fallback.textContent = initials(name);
      element.replaceChildren(fallback);
    };
    element.appendChild(image);
    return;
  }
  const fallback = document.createElement("span");
  fallback.textContent = initials(name);
  element.appendChild(fallback);
}

function updateAuthUI() {
  const user = currentUser;
  const name = user ? displayName(user) : "Guest";
  const provider = user ? providerLabel(user.provider) : "Not signed in";
  const role = user ? roleLabel(user.role) : "Not signed in";

  authUserLabel.textContent = user ? `${name} · ${provider}` : "Not signed in";
  authActionBtn.textContent = user ? "Sign out" : "Sign in";

  sidebarUserName.textContent = name;
  sidebarUserRole.textContent = user ? `${role} account` : "Not signed in";
  sidebarUserProvider.textContent = user ? provider : "";
  sidebarUserProvider.hidden = !user;
  setAvatar(sidebarAvatar, user ? name : "Guest", user?.avatar_url);

  dashboardGuestCard.hidden = Boolean(user);
  dashboardProfileCard.hidden = !user;

  if (user) {
    profileName.textContent = name;
    profileEmail.textContent = user.email || "Email not provided";
    providerBadge.textContent = provider;
    roleBadge.textContent = role;
    roleBadge.className = `role-badge role-${roleClass(user.role)}`;
    profileProviderDetail.textContent = provider;
    profileRoleDetail.textContent = role;
    profileUserId.textContent = user.id ?? "—";
    profileSubject.textContent = user.provider_subject || "—";
    setAvatar(profileAvatar, name, user.avatar_url);
  } else {
    profileName.textContent = "Guest User";
    profileEmail.textContent = "Email not provided";
    providerBadge.textContent = "Local JWT";
    roleBadge.className = "role-badge role-user";
    roleBadge.textContent = "user";
    profileProviderDetail.textContent = "—";
    profileRoleDetail.textContent = "—";
    profileUserId.textContent = "—";
    profileSubject.textContent = "—";
    setAvatar(profileAvatar, "Guest User", null);
  }
}

async function refreshAuth() {
  try {
    const response = await fetch("/auth/me", { credentials: "include" });
    if (response.ok) {
      currentUser = await response.json();
    } else {
      currentUser = null;
      authToken = null;
    }
  } catch (error) {
    currentUser = null;
    authToken = null;
  }
  updateAuthUI();
  return currentUser;
}

async function handleLoginSubmit(event) {
  event.preventDefault();
  hideLoginAlert();
  loginSubmitBtn.disabled = true;
  loginSubmitBtn.textContent = "Signing in...";
  try {
    const response = await fetch("/auth/login", {
      method: "POST",
      credentials: "include",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ email: loginEmail.value.trim(), password: loginPassword.value }),
    });
    const data = await response.json().catch(() => ({}));
    if (!response.ok) {
      showLoginAlert(`${data.message || "Login failed"} (${data.code || response.status})`);
      return;
    }
    authToken = data.access_token || null;
    closeLogin();
    const user = await refreshAuth();
    const signedInName = user ? displayName(user) : data.user ? displayName(data.user) : "User";
    showToast(`Signed in as ${signedInName}`);
    setView("dashboard");
  } catch (error) {
    showLoginAlert(`Could not connect to the server: ${error.message}`);
  } finally {
    loginSubmitBtn.disabled = false;
    loginSubmitBtn.textContent = "Sign in";
  }
}

async function handleLogout() {
  try {
    await fetch("/auth/logout", { method: "POST", credentials: "include" });
  } catch (error) {
    showToast(`Sign-out request failed: ${error.message}`);
  }
  currentUser = null;
  authToken = null;
  await refreshAuth();
  showToast("Signed out successfully.");
  setView("dashboard");
}

authActionBtn.addEventListener("click", () => {
  if (currentUser) handleLogout();
  else openLogin();
});
dashboardSignInBtn.addEventListener("click", openLogin);
profileSignOutBtn.addEventListener("click", handleLogout);
closeLoginBtn.addEventListener("click", closeLogin);
loginCancelBtn.addEventListener("click", closeLogin);
loginForm.addEventListener("submit", handleLoginSubmit);
loginOverlay.addEventListener("click", (event) => {
  if (event.target === loginOverlay) closeLogin();
});

(async function init() {
  await refreshAuth();
  setView("dashboard");
})();
