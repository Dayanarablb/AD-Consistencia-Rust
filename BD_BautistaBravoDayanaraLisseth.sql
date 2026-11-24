--
-- PostgreSQL database dump
--

\restrict TTOxXaSSnqlcQMb1HxpS3ijm3m4Gd21p8ou2bx5lrU1KbihAegecEn7C5Fccx86

-- Dumped from database version 15.18 (Debian 15.18-1.pgdg13+1)
-- Dumped by pg_dump version 15.18 (Debian 15.18-1.pgdg13+1)

SET statement_timeout = 0;
SET lock_timeout = 0;
SET idle_in_transaction_session_timeout = 0;
SET client_encoding = 'UTF8';
SET standard_conforming_strings = on;
SELECT pg_catalog.set_config('search_path', '', false);
SET check_function_bodies = false;
SET xmloption = content;
SET client_min_messages = warning;
SET row_security = off;

SET default_tablespace = '';

SET default_table_access_method = heap;

--
-- Name: medications; Type: TABLE; Schema: public; Owner: postgres
--

CREATE TABLE public.medications (
    medication_id integer NOT NULL,
    generic_name character varying(100) NOT NULL,
    brand_name character varying(100),
    strength character varying(50),
    dosage_form character varying(50),
    drug_class character varying(100)
);


ALTER TABLE public.medications OWNER TO postgres;

--
-- Name: medications_medication_id_seq; Type: SEQUENCE; Schema: public; Owner: postgres
--

CREATE SEQUENCE public.medications_medication_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


ALTER TABLE public.medications_medication_id_seq OWNER TO postgres;

--
-- Name: medications_medication_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: postgres
--

ALTER SEQUENCE public.medications_medication_id_seq OWNED BY public.medications.medication_id;


--
-- Name: patients; Type: TABLE; Schema: public; Owner: postgres
--

CREATE TABLE public.patients (
    patient_id integer NOT NULL,
    first_name character varying(50),
    last_name character varying(50),
    date_of_birth date,
    phone_number character varying(20),
    email character varying(100)
);


ALTER TABLE public.patients OWNER TO postgres;

--
-- Name: patients_patient_id_seq; Type: SEQUENCE; Schema: public; Owner: postgres
--

CREATE SEQUENCE public.patients_patient_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


ALTER TABLE public.patients_patient_id_seq OWNER TO postgres;

--
-- Name: patients_patient_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: postgres
--

ALTER SEQUENCE public.patients_patient_id_seq OWNED BY public.patients.patient_id;


--
-- Name: pharmacies; Type: TABLE; Schema: public; Owner: postgres
--

CREATE TABLE public.pharmacies (
    pharmacy_id integer NOT NULL,
    pharmacy_name character varying(100),
    city character varying(50),
    state character varying(2)
);


ALTER TABLE public.pharmacies OWNER TO postgres;

--
-- Name: pharmacies_pharmacy_id_seq; Type: SEQUENCE; Schema: public; Owner: postgres
--

CREATE SEQUENCE public.pharmacies_pharmacy_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


ALTER TABLE public.pharmacies_pharmacy_id_seq OWNER TO postgres;

--
-- Name: pharmacies_pharmacy_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: postgres
--

ALTER SEQUENCE public.pharmacies_pharmacy_id_seq OWNED BY public.pharmacies.pharmacy_id;


--
-- Name: prescribers; Type: TABLE; Schema: public; Owner: postgres
--

CREATE TABLE public.prescribers (
    prescriber_id integer NOT NULL,
    first_name character varying(50) NOT NULL,
    last_name character varying(50) NOT NULL,
    specialty character varying(100),
    npi character varying(20)
);


ALTER TABLE public.prescribers OWNER TO postgres;

--
-- Name: prescribers_prescriber_id_seq; Type: SEQUENCE; Schema: public; Owner: postgres
--

CREATE SEQUENCE public.prescribers_prescriber_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


ALTER TABLE public.prescribers_prescriber_id_seq OWNER TO postgres;

--
-- Name: prescribers_prescriber_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: postgres
--

ALTER SEQUENCE public.prescribers_prescriber_id_seq OWNED BY public.prescribers.prescriber_id;


--
-- Name: prescriptions; Type: TABLE; Schema: public; Owner: postgres
--

CREATE TABLE public.prescriptions (
    prescription_id integer NOT NULL,
    patient_id integer NOT NULL,
    medication_id integer NOT NULL,
    directions character varying(100),
    quantity integer,
    prescriber_id integer,
    pharmacy_id integer,
    fill_date date,
    days_supply integer,
    refills_remaining integer
);


ALTER TABLE public.prescriptions OWNER TO postgres;

--
-- Name: prescriptions_prescription_id_seq; Type: SEQUENCE; Schema: public; Owner: postgres
--

CREATE SEQUENCE public.prescriptions_prescription_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


ALTER TABLE public.prescriptions_prescription_id_seq OWNER TO postgres;

--
-- Name: prescriptions_prescription_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: postgres
--

ALTER SEQUENCE public.prescriptions_prescription_id_seq OWNED BY public.prescriptions.prescription_id;


--
-- Name: medications medication_id; Type: DEFAULT; Schema: public; Owner: postgres
--

ALTER TABLE ONLY public.medications ALTER COLUMN medication_id SET DEFAULT nextval('public.medications_medication_id_seq'::regclass);


--
-- Name: patients patient_id; Type: DEFAULT; Schema: public; Owner: postgres
--

ALTER TABLE ONLY public.patients ALTER COLUMN patient_id SET DEFAULT nextval('public.patients_patient_id_seq'::regclass);


--
-- Name: pharmacies pharmacy_id; Type: DEFAULT; Schema: public; Owner: postgres
--

ALTER TABLE ONLY public.pharmacies ALTER COLUMN pharmacy_id SET DEFAULT nextval('public.pharmacies_pharmacy_id_seq'::regclass);


--
-- Name: prescribers prescriber_id; Type: DEFAULT; Schema: public; Owner: postgres
--

ALTER TABLE ONLY public.prescribers ALTER COLUMN prescriber_id SET DEFAULT nextval('public.prescribers_prescriber_id_seq'::regclass);


--
-- Name: prescriptions prescription_id; Type: DEFAULT; Schema: public; Owner: postgres
--

ALTER TABLE ONLY public.prescriptions ALTER COLUMN prescription_id SET DEFAULT nextval('public.prescriptions_prescription_id_seq'::regclass);


--
-- Data for Name: medications; Type: TABLE DATA; Schema: public; Owner: postgres
--

COPY public.medications (medication_id, generic_name, brand_name, strength, dosage_form, drug_class) FROM stdin;
1	Ibuprofen	Advil	200 mg	Tablet	NSAID
2	Acetaminophen	Tylenol	500 mg	Tablet	Analgesic
3	Amoxicillin	Amoxil	500 mg	Capsule	Antibiotic
4	Lisinopril	Prinivil	10 mg	Tablet	ACE Inhibitor
5	Atorvastatin	Lipitor	20 mg	Tablet	Statin
6	Metformin	Glucophage	500 mg	Tablet	Antidiabetic
7	Azithromycin	Zithromax	250 mg	Tablet	Antibiotic
8	Cephalexin	Keflex	500 mg	Capsule	Antibiotic
9	Albuterol	Ventolin	90 mcg	Inhaler	Bronchodilator
10	Omeprazole	Prilosec	20 mg	Capsule	PPI
11	Doxycycline	Vibramycin	100 mg	Capsule	Antibiotic
\.


--
-- Data for Name: patients; Type: TABLE DATA; Schema: public; Owner: postgres
--

COPY public.patients (patient_id, first_name, last_name, date_of_birth, phone_number, email) FROM stdin;
1	John	Smith	1980-05-15	555-1234	john@example.com
2	Mary	Jones	1992-08-22	555-5678	mary@example.com
3	Robert	Brown	1975-03-10	555-1111	robert@example.com
4	Linda	Davis	1968-11-02	555-2222	linda@example.com
5	Michael	Wilson	1989-07-19	555-3333	michael@example.com
6	Patricia	Moore	1955-01-30	555-4444	patricia@example.com
7	James	Taylor	2001-09-14	555-5555	james@example.com
8	James	Wilson	1956-03-14	555-1111	jwilson@email.com
9	Sarah	Johnson	1988-07-22	555-1112	sjohnson@email.com
10	Michael	Brown	1974-11-09	555-1113	mbrown@email.com
11	Emily	Davis	1995-02-17	555-1114	edavis@email.com
12	Robert	Taylor	1968-06-28	555-1115	rtaylor@email.com
13	Ashley	Thomas	1991-09-30	555-1116	athomas@email.com
14	Daniel	Anderson	1982-12-05	555-1117	danderson@email.com
15	Olivia	Martin	2000-01-19	555-1118	omartin@email.com
16	William	White	1950-08-11	555-1119	wwhite@email.com
17	Sophia	Moore	1998-04-03	555-1120	smoore@email.com
\.


--
-- Data for Name: pharmacies; Type: TABLE DATA; Schema: public; Owner: postgres
--

COPY public.pharmacies (pharmacy_id, pharmacy_name, city, state) FROM stdin;
1	CVS	Knoxville	TN
2	Walgreens	Maryville	TN
3	Walmart Pharmacy	Alcoa	TN
\.


--
-- Data for Name: prescribers; Type: TABLE DATA; Schema: public; Owner: postgres
--

COPY public.prescribers (prescriber_id, first_name, last_name, specialty, npi) FROM stdin;
1	Sarah	Miller	Family Medicine	1234567890
2	David	Chen	Internal Medicine	2345678901
3	Emily	Roberts	Pediatrics	3456789012
\.


--
-- Data for Name: prescriptions; Type: TABLE DATA; Schema: public; Owner: postgres
--

COPY public.prescriptions (prescription_id, patient_id, medication_id, directions, quantity, prescriber_id, pharmacy_id, fill_date, days_supply, refills_remaining) FROM stdin;
2	1	5	Take 1 tablet daily	90	2	1	2026-01-05	90	1
3	1	11	Take 1 capsule daily	30	2	1	2026-02-12	30	2
4	1	1	Take 1 tablet every 6 hours as needed	30	1	1	2026-02-10	10	0
5	1	2	Take 2 tablets every 8 hours as needed	60	2	2	2026-02-16	10	0
6	2	3	Take 1 capsule three times daily	21	3	3	2026-06-05	7	0
7	2	11	Take 1 capsule daily before breakfast	30	2	2	2026-01-08	30	3
8	3	6	Take 1 tablet twice daily	60	2	3	2026-01-12	30	2
9	3	5	Take 1 tablet daily	90	2	3	2026-01-10	90	1
10	4	4	Take 1 tablet daily	90	1	2	2026-01-12	90	1
11	4	5	Take 1 tablet daily	90	2	2	2026-02-18	90	1
12	5	6	Take 1 tablet twice daily	60	2	1	2026-01-25	30	4
13	5	10	Inhale 2 puffs every 4-6 hours as needed	1	3	1	2026-01-15	30	1
14	6	4	Take 1 tablet daily	90	1	1	2026-02-22	90	1
15	6	6	Take 1 tablet twice daily	180	2	1	2026-01-17	90	2
16	6	5	Take 1 tablet daily	90	2	1	2026-01-17	90	1
17	7	7	Take 2 tablets on day 1, then 1 tablet daily	6	3	2	2026-01-20	5	0
18	8	8	Take 1 capsule four times daily	28	3	3	2026-01-22	7	0
19	8	1	Take 1 tablet every 6 hours as needed	30	3	3	2026-02-24	10	0
20	9	11	Take 1 capsule daily	30	2	2	2026-01-23	30	3
21	9	8	Take 1 capsule four times daily	28	3	2	2026-02-26	7	0
22	10	6	Take 1 tablet twice daily	60	2	1	2026-01-25	30	4
23	11	9	Take 1 capsule twice daily	14	3	3	2026-01-27	7	0
24	12	4	Take 1 tablet daily	30	1	2	2026-02-01	30	5
25	12	11	Take 1 capsule daily	30	2	2	2026-02-01	30	2
26	13	7	Take 2 tablets on day 1, then 1 tablet daily	6	3	1	2026-02-03	5	0
27	13	10	Inhale 2 puffs every 4-6 hours as needed	1	3	1	2026-02-28	30	1
28	14	5	Take 1 tablet daily	90	2	2	2026-02-04	90	1
29	14	4	Take 1 tablet daily	90	1	2	2026-02-04	90	1
30	15	10	Inhale 2 puffs every 4-6 hours as needed	1	3	3	2026-02-06	30	2
31	16	10	Inhale 2 puffs every 4-6 hours as needed	1	3	3	2026-02-08	30	5
32	16	11	Take 1 capsule daily	30	2	3	2026-02-08	30	3
33	17	9	Take 1 capsule twice daily	14	3	1	2026-02-10	7	0
34	17	1	Take 1 tablet every 6 hours as needed	30	3	1	2026-02-10	10	0
1	1	4	Take 1 tablet daily	91	1	1	2026-01-05	90	2
46	1	3	Tomar 1 tableta al día	30	1	1	2026-11-20	30	2
50	1	6	Prueba de concurrencia	15	1	1	2026-11-23	15	1
51	1	7	Evidencia durabilidad	10	1	1	2026-11-23	10	0
56	1	8	Evidencia Figura 18 - creada	20	1	1	2026-11-23	20	1
\.


--
-- Name: medications_medication_id_seq; Type: SEQUENCE SET; Schema: public; Owner: postgres
--

SELECT pg_catalog.setval('public.medications_medication_id_seq', 11, true);


--
-- Name: patients_patient_id_seq; Type: SEQUENCE SET; Schema: public; Owner: postgres
--

SELECT pg_catalog.setval('public.patients_patient_id_seq', 17, true);


--
-- Name: pharmacies_pharmacy_id_seq; Type: SEQUENCE SET; Schema: public; Owner: postgres
--

SELECT pg_catalog.setval('public.pharmacies_pharmacy_id_seq', 3, true);


--
-- Name: prescribers_prescriber_id_seq; Type: SEQUENCE SET; Schema: public; Owner: postgres
--

SELECT pg_catalog.setval('public.prescribers_prescriber_id_seq', 3, true);


--
-- Name: prescriptions_prescription_id_seq; Type: SEQUENCE SET; Schema: public; Owner: postgres
--

SELECT pg_catalog.setval('public.prescriptions_prescription_id_seq', 56, true);


--
-- Name: medications medications_pkey; Type: CONSTRAINT; Schema: public; Owner: postgres
--

ALTER TABLE ONLY public.medications
    ADD CONSTRAINT medications_pkey PRIMARY KEY (medication_id);


--
-- Name: patients patients_pkey; Type: CONSTRAINT; Schema: public; Owner: postgres
--

ALTER TABLE ONLY public.patients
    ADD CONSTRAINT patients_pkey PRIMARY KEY (patient_id);


--
-- Name: pharmacies pharmacies_pkey; Type: CONSTRAINT; Schema: public; Owner: postgres
--

ALTER TABLE ONLY public.pharmacies
    ADD CONSTRAINT pharmacies_pkey PRIMARY KEY (pharmacy_id);


--
-- Name: prescribers prescribers_pkey; Type: CONSTRAINT; Schema: public; Owner: postgres
--

ALTER TABLE ONLY public.prescribers
    ADD CONSTRAINT prescribers_pkey PRIMARY KEY (prescriber_id);


--
-- Name: prescriptions prescriptions_pkey; Type: CONSTRAINT; Schema: public; Owner: postgres
--

ALTER TABLE ONLY public.prescriptions
    ADD CONSTRAINT prescriptions_pkey PRIMARY KEY (prescription_id);


--
-- Name: prescriptions fk_pharmacy; Type: FK CONSTRAINT; Schema: public; Owner: postgres
--

ALTER TABLE ONLY public.prescriptions
    ADD CONSTRAINT fk_pharmacy FOREIGN KEY (pharmacy_id) REFERENCES public.pharmacies(pharmacy_id);


--
-- Name: prescriptions fk_prescriber; Type: FK CONSTRAINT; Schema: public; Owner: postgres
--

ALTER TABLE ONLY public.prescriptions
    ADD CONSTRAINT fk_prescriber FOREIGN KEY (prescriber_id) REFERENCES public.prescribers(prescriber_id);


--
-- Name: prescriptions prescriptions_medication_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: postgres
--

ALTER TABLE ONLY public.prescriptions
    ADD CONSTRAINT prescriptions_medication_id_fkey FOREIGN KEY (medication_id) REFERENCES public.medications(medication_id);


--
-- Name: prescriptions prescriptions_patient_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: postgres
--

ALTER TABLE ONLY public.prescriptions
    ADD CONSTRAINT prescriptions_patient_id_fkey FOREIGN KEY (patient_id) REFERENCES public.patients(patient_id);


--
-- PostgreSQL database dump complete
--

\unrestrict TTOxXaSSnqlcQMb1HxpS3ijm3m4Gd21p8ou2bx5lrU1KbihAegecEn7C5Fccx86

