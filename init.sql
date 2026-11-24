-- public.medications definition

-- Drop table

-- DROP TABLE public.medications;

CREATE TABLE public.medications (
	medication_id serial4 NOT NULL,
	generic_name varchar(100) NOT NULL,
	brand_name varchar(100) NULL,
	strength varchar(50) NULL,
	dosage_form varchar(50) NULL,
	drug_class varchar(100) NULL,
	CONSTRAINT medications_pkey PRIMARY KEY (medication_id)
);


-- public.patients definition

-- Drop table

-- DROP TABLE public.patients;

CREATE TABLE public.patients (
	patient_id serial4 NOT NULL,
	first_name varchar(50) NULL,
	last_name varchar(50) NULL,
	date_of_birth date NULL,
	phone_number varchar(20) NULL,
	email varchar(100) NULL,
	CONSTRAINT patients_pkey PRIMARY KEY (patient_id)
);


-- public.pharmacies definition

-- Drop table

-- DROP TABLE public.pharmacies;

CREATE TABLE public.pharmacies (
	pharmacy_id serial4 NOT NULL,
	pharmacy_name varchar(100) NULL,
	city varchar(50) NULL,
	state varchar(2) NULL,
	CONSTRAINT pharmacies_pkey PRIMARY KEY (pharmacy_id)
);


-- public.prescribers definition

-- Drop table

-- DROP TABLE public.prescribers;

CREATE TABLE public.prescribers (
	prescriber_id serial4 NOT NULL,
	first_name varchar(50) NOT NULL,
	last_name varchar(50) NOT NULL,
	specialty varchar(100) NULL,
	npi varchar(20) NULL,
	CONSTRAINT prescribers_pkey PRIMARY KEY (prescriber_id)
);


-- public.prescriptions definition

-- Drop table

-- DROP TABLE public.prescriptions;

CREATE TABLE public.prescriptions (
	prescription_id serial4 NOT NULL,
	patient_id int4 NOT NULL,
	medication_id int4 NOT NULL,
	directions varchar(100) NULL,
	quantity int4 NULL,
	prescriber_id int4 NULL,
	pharmacy_id int4 NULL,
	fill_date date NULL,
	days_supply int4 NULL,
	refills_remaining int4 NULL,
	CONSTRAINT prescriptions_pkey PRIMARY KEY (prescription_id),
	CONSTRAINT fk_pharmacy FOREIGN KEY (pharmacy_id) REFERENCES public.pharmacies(pharmacy_id),
	CONSTRAINT fk_prescriber FOREIGN KEY (prescriber_id) REFERENCES public.prescribers(prescriber_id),
	CONSTRAINT prescriptions_medication_id_fkey FOREIGN KEY (medication_id) REFERENCES public.medications(medication_id),
	CONSTRAINT prescriptions_patient_id_fkey FOREIGN KEY (patient_id) REFERENCES public.patients(patient_id)
);
INSERT INTO public.medications (generic_name,brand_name,strength,dosage_form,drug_class) VALUES ('Ibuprofen','Advil','200 mg','Tablet','NSAID');
INSERT INTO public.medications (generic_name,brand_name,strength,dosage_form,drug_class) VALUES ('Acetaminophen','Tylenol','500 mg','Tablet','Analgesic');
INSERT INTO public.medications (generic_name,brand_name,strength,dosage_form,drug_class) VALUES ('Amoxicillin','Amoxil','500 mg','Capsule','Antibiotic');
INSERT INTO public.medications (generic_name,brand_name,strength,dosage_form,drug_class) VALUES ('Lisinopril','Prinivil','10 mg','Tablet','ACE Inhibitor');
INSERT INTO public.medications (generic_name,brand_name,strength,dosage_form,drug_class) VALUES ('Atorvastatin','Lipitor','20 mg','Tablet','Statin');
INSERT INTO public.medications (generic_name,brand_name,strength,dosage_form,drug_class) VALUES ('Metformin','Glucophage','500 mg','Tablet','Antidiabetic');
INSERT INTO public.medications (generic_name,brand_name,strength,dosage_form,drug_class) VALUES ('Azithromycin','Zithromax','250 mg','Tablet','Antibiotic');
INSERT INTO public.medications (generic_name,brand_name,strength,dosage_form,drug_class) VALUES ('Cephalexin','Keflex','500 mg','Capsule','Antibiotic');
INSERT INTO public.medications (generic_name,brand_name,strength,dosage_form,drug_class) VALUES ('Albuterol','Ventolin','90 mcg','Inhaler','Bronchodilator');
INSERT INTO public.medications (generic_name,brand_name,strength,dosage_form,drug_class) VALUES ('Omeprazole','Prilosec','20 mg','Capsule','PPI');
INSERT INTO public.medications (generic_name,brand_name,strength,dosage_form,drug_class) VALUES ('Doxycycline','Vibramycin','100 mg','Capsule','Antibiotic');
INSERT INTO public.patients (first_name,last_name,date_of_birth,phone_number,email) VALUES ('John','Smith','1980-05-15','555-1234','john@example.com');
INSERT INTO public.patients (first_name,last_name,date_of_birth,phone_number,email) VALUES ('Mary','Jones','1992-08-22','555-5678','mary@example.com');
INSERT INTO public.patients (first_name,last_name,date_of_birth,phone_number,email) VALUES ('Robert','Brown','1975-03-10','555-1111','robert@example.com');
INSERT INTO public.patients (first_name,last_name,date_of_birth,phone_number,email) VALUES ('Linda','Davis','1968-11-02','555-2222','linda@example.com');
INSERT INTO public.patients (first_name,last_name,date_of_birth,phone_number,email) VALUES ('Michael','Wilson','1989-07-19','555-3333','michael@example.com');
INSERT INTO public.patients (first_name,last_name,date_of_birth,phone_number,email) VALUES ('Patricia','Moore','1955-01-30','555-4444','patricia@example.com');
INSERT INTO public.patients (first_name,last_name,date_of_birth,phone_number,email) VALUES ('James','Taylor','2001-09-14','555-5555','james@example.com');
INSERT INTO public.patients (first_name,last_name,date_of_birth,phone_number,email) VALUES ('James','Wilson','1956-03-14','555-1111','jwilson@email.com');
INSERT INTO public.patients (first_name,last_name,date_of_birth,phone_number,email) VALUES ('Sarah','Johnson','1988-07-22','555-1112','sjohnson@email.com');
INSERT INTO public.patients (first_name,last_name,date_of_birth,phone_number,email) VALUES ('Michael','Brown','1974-11-09','555-1113','mbrown@email.com');
INSERT INTO public.patients (first_name,last_name,date_of_birth,phone_number,email) VALUES ('Emily','Davis','1995-02-17','555-1114','edavis@email.com');
INSERT INTO public.patients (first_name,last_name,date_of_birth,phone_number,email) VALUES ('Robert','Taylor','1968-06-28','555-1115','rtaylor@email.com');
INSERT INTO public.patients (first_name,last_name,date_of_birth,phone_number,email) VALUES ('Ashley','Thomas','1991-09-30','555-1116','athomas@email.com');
INSERT INTO public.patients (first_name,last_name,date_of_birth,phone_number,email) VALUES ('Daniel','Anderson','1982-12-05','555-1117','danderson@email.com');
INSERT INTO public.patients (first_name,last_name,date_of_birth,phone_number,email) VALUES ('Olivia','Martin','2000-01-19','555-1118','omartin@email.com');
INSERT INTO public.patients (first_name,last_name,date_of_birth,phone_number,email) VALUES ('William','White','1950-08-11','555-1119','wwhite@email.com');
INSERT INTO public.patients (first_name,last_name,date_of_birth,phone_number,email) VALUES ('Sophia','Moore','1998-04-03','555-1120','smoore@email.com');
INSERT INTO public.pharmacies (pharmacy_name,city,state) VALUES ('CVS','Knoxville','TN');
INSERT INTO public.pharmacies (pharmacy_name,city,state) VALUES ('Walgreens','Maryville','TN');
INSERT INTO public.pharmacies (pharmacy_name,city,state) VALUES ('Walmart Pharmacy','Alcoa','TN');
INSERT INTO public.prescribers (first_name,last_name,specialty,npi) VALUES ('Sarah','Miller','Family Medicine','1234567890');
INSERT INTO public.prescribers (first_name,last_name,specialty,npi) VALUES ('David','Chen','Internal Medicine','2345678901');
INSERT INTO public.prescribers (first_name,last_name,specialty,npi) VALUES ('Emily','Roberts','Pediatrics','3456789012');
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (1,4,'Take 1 tablet daily',90,1,1,'2026-01-05',90,2);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (1,5,'Take 1 tablet daily',90,2,1,'2026-01-05',90,1);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (1,11,'Take 1 capsule daily',30,2,1,'2026-02-12',30,2);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (1,1,'Take 1 tablet every 6 hours as needed',30,1,1,'2026-02-10',10,0);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (1,2,'Take 2 tablets every 8 hours as needed',60,2,2,'2026-02-16',10,0);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (2,3,'Take 1 capsule three times daily',21,3,3,'2026-06-05',7,0);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (2,11,'Take 1 capsule daily before breakfast',30,2,2,'2026-01-08',30,3);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (3,6,'Take 1 tablet twice daily',60,2,3,'2026-01-12',30,2);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (3,5,'Take 1 tablet daily',90,2,3,'2026-01-10',90,1);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (4,4,'Take 1 tablet daily',90,1,2,'2026-01-12',90,1);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (4,5,'Take 1 tablet daily',90,2,2,'2026-02-18',90,1);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (5,6,'Take 1 tablet twice daily',60,2,1,'2026-01-25',30,4);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (5,10,'Inhale 2 puffs every 4-6 hours as needed',1,3,1,'2026-01-15',30,1);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (6,4,'Take 1 tablet daily',90,1,1,'2026-02-22',90,1);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (6,6,'Take 1 tablet twice daily',180,2,1,'2026-01-17',90,2);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (6,5,'Take 1 tablet daily',90,2,1,'2026-01-17',90,1);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (7,7,'Take 2 tablets on day 1, then 1 tablet daily',6,3,2,'2026-01-20',5,0);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (8,8,'Take 1 capsule four times daily',28,3,3,'2026-01-22',7,0);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (8,1,'Take 1 tablet every 6 hours as needed',30,3,3,'2026-02-24',10,0);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (9,11,'Take 1 capsule daily',30,2,2,'2026-01-23',30,3);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (9,8,'Take 1 capsule four times daily',28,3,2,'2026-02-26',7,0);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (10,6,'Take 1 tablet twice daily',60,2,1,'2026-01-25',30,4);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (11,9,'Take 1 capsule twice daily',14,3,3,'2026-01-27',7,0);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (12,4,'Take 1 tablet daily',30,1,2,'2026-02-01',30,5);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (12,11,'Take 1 capsule daily',30,2,2,'2026-02-01',30,2);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (13,7,'Take 2 tablets on day 1, then 1 tablet daily',6,3,1,'2026-02-03',5,0);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (13,10,'Inhale 2 puffs every 4-6 hours as needed',1,3,1,'2026-02-28',30,1);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (14,5,'Take 1 tablet daily',90,2,2,'2026-02-04',90,1);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (14,4,'Take 1 tablet daily',90,1,2,'2026-02-04',90,1);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (15,10,'Inhale 2 puffs every 4-6 hours as needed',1,3,3,'2026-02-06',30,2);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (16,10,'Inhale 2 puffs every 4-6 hours as needed',1,3,3,'2026-02-08',30,5);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (16,11,'Take 1 capsule daily',30,2,3,'2026-02-08',30,3);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (17,9,'Take 1 capsule twice daily',14,3,1,'2026-02-10',7,0);
INSERT INTO public.prescriptions (patient_id,medication_id,directions,quantity,prescriber_id,pharmacy_id,fill_date,days_supply,refills_remaining) VALUES (17,1,'Take 1 tablet every 6 hours as needed',30,3,1,'2026-02-10',10,0);
