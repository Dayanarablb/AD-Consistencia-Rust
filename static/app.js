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
    const response = await fetch("/prescriptions");
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    renderPrescriptions(await response.json());
  } catch (error) {
    appendEmptyRow(tbody, 7, `No se pudieron cargar las prescripciones: ${error.message}`);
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
    const response = await fetch("/patients");
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    renderPatients(await response.json());
  } catch (error) {
    appendEmptyRow(patientsBody, 6, `No se pudieron cargar los pacientes: ${error.message}`);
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
    const response = await fetch("/medications");
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    renderMedications(await response.json());
  } catch (error) {
    appendEmptyRow(medicationsBody, 6, `No se pudieron cargar los medicamentos: ${error.message}`);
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
      showModalAlert("Patient ID y Medication ID son obligatorios.");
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
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(payload),
    });

    if (response.ok) {
      closeModal();
      await loadPrescriptions();
      showToast(
        isEdit
          ? "Prescripción actualizada correctamente"
          : "Prescripción creada correctamente",
      );
      return;
    }

    const detail = await response.text();

    if (!isEdit && response.status === 500) {
      showModalAlert(`ROLLBACK: la prescripción no fue guardada. Detalle: ${detail || "error interno"}`);
      return;
    }

    const action = isEdit ? "actualizar" : "guardar";
    showModalAlert(`No se pudo ${action} la prescripción (HTTP ${response.status}). ${detail}`);
  } catch (error) {
    showModalAlert(`No se pudo conectar con el servidor: ${error.message}`);
  } finally {
    submitBtn.disabled = false;
    submitBtn.textContent = isEdit ? "Save Changes" : "Create Prescription";
  }
}

async function deletePrescription(item) {
  if (!confirm(`¿Eliminar la prescripción #${item.prescription_id}?`)) return;

  try {
    const response = await fetch(`/prescriptions/${item.prescription_id}`, { method: "DELETE" });
    if (response.ok) {
      await loadPrescriptions();
      showToast("Prescripción eliminada correctamente");
      return;
    }
    const detail = await response.text();
    window.alert(`No se pudo eliminar la prescripción (HTTP ${response.status}). ${detail}`);
  } catch (error) {
    window.alert(`No se pudo conectar con el servidor: ${error.message}`);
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
  if (event.key === "Escape" && !modalOverlay.hidden) closeModal();
});

setView("prescriptions");
