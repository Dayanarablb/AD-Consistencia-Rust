/*
==================================================
 Pharmacy Prescription Analytics
 Author: Henry Crettol
 Database: PostgreSQL

 Description:
 This project was developed to strengthen SQL 
 skills relevant to pharmacy informatics and 
 healthcare analytics. It demonstrates relational 
 database design, data querying, and reporting 
 using a simulated community pharmacy dataset.
==================================================
*/

-- =====================================================
-- Query 1: Top Prescribed Medications
--
-- Business Question:
-- Which medications are prescribed most frequently?
--
-- Purpose:
-- Identifies the medications most commonly prescribed
-- within the pharmacy database, helping illustrate
-- prescribing trends and medication utilization.
-- =====================================================

SELECT
    m.generic_name,
    m.brand_name,
    COUNT(*) AS times_prescribed
FROM prescriptions pr
JOIN medications m
    ON pr.medication_id = m.medication_id
GROUP BY
    m.generic_name,
    m.brand_name
ORDER BY times_prescribed DESC;

-- =====================================================
-- Query 2: Prescription Count by Drug Class
--
-- Business Question:
-- Which therapeutic drug classes are prescribed most often?
--
-- Purpose:
-- Summarizes prescription volume by therapeutic class
-- to better understand overall medication utilization.
-- =====================================================

SELECT
    m.drug_class,
    COUNT(*) AS prescription_count
FROM prescriptions pr
JOIN medications m
    ON pr.medication_id = m.medication_id
GROUP BY
    m.drug_class
ORDER BY prescription_count DESC;

-- =====================================================
-- Query 3: Top Prescribers
--
-- Business Question:
-- Which healthcare providers write the greatest number
-- of prescriptions?
--
-- Purpose:
-- Ranks prescribers based on prescription volume to
-- identify prescribing activity across providers.
-- =====================================================

SELECT
    pr2.first_name || ' ' || pr2.last_name AS prescriber,
    pr2.specialty,
    COUNT(*) AS prescriptions_written
FROM prescriptions pr
JOIN prescribers pr2
    ON pr.prescriber_id = pr2.prescriber_id
GROUP BY
    pr2.first_name,
    pr2.last_name,
    pr2.specialty
ORDER BY prescriptions_written DESC;

-- =====================================================
-- Query 4: Prescription Volume by Pharmacy
--
-- Business Question:
-- Which pharmacies fill the highest number of prescriptions?
--
-- Purpose:
-- Compares prescription volume across pharmacies to
-- evaluate dispensing activity.
-- =====================================================

SELECT
    ph.pharmacy_name,
    m.generic_name,
    COUNT(*) AS prescriptions_filled
FROM prescriptions pr
JOIN pharmacies ph
    ON pr.pharmacy_id = ph.pharmacy_id
JOIN medications m
    ON pr.medication_id = m.medication_id
GROUP BY
    ph.pharmacy_name,
    m.generic_name
ORDER BY
    ph.pharmacy_name,
    prescriptions_filled DESC;

-- =====================================================
-- Query 5: Patient Medication Burden
--
-- Business Question:
-- Which patients currently have the greatest number
-- of prescriptions?
--
-- Purpose:
-- Identifies patients managing multiple medications,
-- demonstrating how SQL can summarize patient-level data.
-- =====================================================

SELECT
    p.first_name || ' ' || p.last_name AS patient,
    COUNT(*) AS active_prescriptions
FROM prescriptions pr
JOIN patients p
    ON pr.patient_id = p.patient_id
GROUP BY
    p.first_name,
    p.last_name
ORDER BY active_prescriptions DESC;

-- =====================================================
-- Query 6: Average Days Supply by Pharmacy
--
-- Business Question:
-- What is the average prescription days' supply
-- dispensed at each pharmacy?
--
-- Purpose:
-- Calculates the average duration of prescriptions
-- filled at each pharmacy for comparison.
-- =====================================================

SELECT
    ph.pharmacy_name,
    ROUND(AVG(pr.days_supply), 1) AS avg_days_supply
FROM prescriptions pr
JOIN pharmacies ph
    ON pr.pharmacy_id = ph.pharmacy_id
GROUP BY
    ph.pharmacy_name
ORDER BY avg_days_supply DESC;

/*
===========================================================
End of Pharmacy Prescription Analytics
===========================================================
*/