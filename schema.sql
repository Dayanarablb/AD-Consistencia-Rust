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