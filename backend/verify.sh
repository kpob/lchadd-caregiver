#!/usr/bin/env bash
# verify.sh — End-to-end API verification script for lchadd-caregiver backend
#
# Usage:
#   chmod +x verify.sh
#   ./verify.sh
#
# Prerequisites: curl, jq
# The server must be running on localhost:3000 before executing this script.

set -euo pipefail

BASE="http://localhost:3000"
BOLD=$(tput bold 2>/dev/null || echo "")
RESET=$(tput sgr0 2>/dev/null || echo "")
GREEN="\033[0;32m"
RED="\033[0;31m"
NC="\033[0m"

pass() { echo -e "  ${GREEN}✓${NC} $1"; }
fail() { echo -e "  ${RED}✗${NC} $1"; exit 1; }
section() { echo; echo "${BOLD}=== $1 ===${RESET}"; }

# ── Health ────────────────────────────────────────────────────────────────────
section "Health check"
STATUS=$(curl -sf "$BASE/health" | jq -r '.status')
[ "$STATUS" = "ok" ] && pass "GET /health → status=ok" || fail "GET /health failed"

# ── Register Caregiver A ──────────────────────────────────────────────────────
section "Auth — register"
EMAIL_A="caregiver_a_$$@example.com"
REGISTER_A=$(curl -sf -X POST "$BASE/auth/register" \
  -H "Content-Type: application/json" \
  -d "{\"email\":\"$EMAIL_A\",\"password\":\"secret123\",\"full_name\":\"Caregiver Alpha\"}")
TOKEN_A=$(echo "$REGISTER_A" | jq -r '.token')
CG_A_ID=$(echo "$REGISTER_A" | jq -r '.caregiver_id')
[ -n "$TOKEN_A" ] && pass "Registered caregiver A (id=$CG_A_ID)" || fail "Registration failed"

# Duplicate email should fail
DUP=$(curl -s -o /dev/null -w "%{http_code}" -X POST "$BASE/auth/register" \
  -H "Content-Type: application/json" \
  -d "{\"email\":\"$EMAIL_A\",\"password\":\"x\",\"full_name\":\"Dup\"}")
[ "$DUP" = "400" ] && pass "Duplicate email rejected (HTTP 400)" || fail "Duplicate email should return 400, got $DUP"

# ── Register Caregiver B ──────────────────────────────────────────────────────
EMAIL_B="caregiver_b_$$@example.com"
REGISTER_B=$(curl -sf -X POST "$BASE/auth/register" \
  -H "Content-Type: application/json" \
  -d "{\"email\":\"$EMAIL_B\",\"password\":\"secret456\",\"full_name\":\"Caregiver Beta\"}")
TOKEN_B=$(echo "$REGISTER_B" | jq -r '.token')
CG_B_ID=$(echo "$REGISTER_B" | jq -r '.caregiver_id')
[ -n "$TOKEN_B" ] && pass "Registered caregiver B (id=$CG_B_ID)" || fail "Registration of B failed"

# ── Login ─────────────────────────────────────────────────────────────────────
section "Auth — login"
LOGIN=$(curl -sf -X POST "$BASE/auth/login" \
  -H "Content-Type: application/json" \
  -d "{\"email\":\"$EMAIL_A\",\"password\":\"secret123\"}")
LOGIN_TOKEN=$(echo "$LOGIN" | jq -r '.token')
[ -n "$LOGIN_TOKEN" ] && pass "Login successful, token received" || fail "Login failed"

BAD_LOGIN=$(curl -s -o /dev/null -w "%{http_code}" -X POST "$BASE/auth/login" \
  -H "Content-Type: application/json" \
  -d "{\"email\":\"$EMAIL_A\",\"password\":\"wrongpassword\"}")
[ "$BAD_LOGIN" = "401" ] && pass "Wrong password rejected (HTTP 401)" || fail "Wrong password should return 401, got $BAD_LOGIN"

# ── Unauthenticated access blocked ───────────────────────────────────────────
section "Auth — protected routes require token"
UNAUTH=$(curl -s -o /dev/null -w "%{http_code}" "$BASE/symptoms")
[ "$UNAUTH" = "401" ] && pass "GET /symptoms without token → 401" || fail "Expected 401 without token, got $UNAUTH"

# ── Create Patient ────────────────────────────────────────────────────────────
section "Patients — create"
PATIENT=$(curl -sf -X POST "$BASE/patients" \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $TOKEN_A" \
  -d '{"full_name":"Jordan Smith","date_of_birth":"2017-06-15"}')
PATIENT_ID=$(echo "$PATIENT" | jq -r '.id')
[ -n "$PATIENT_ID" ] && pass "Created patient (id=$PATIENT_ID)" || fail "Patient creation failed"

# ── List Patients for Caregiver A ─────────────────────────────────────────────
section "Patients — list"
PATIENTS=$(curl -sf "$BASE/patients" -H "Authorization: Bearer $TOKEN_A")
COUNT=$(echo "$PATIENTS" | jq 'length')
[ "$COUNT" -ge 1 ] && pass "Caregiver A sees $COUNT patient(s)" || fail "Expected at least 1 patient"

# Caregiver B should see 0 patients (not linked yet)
PATIENTS_B=$(curl -sf "$BASE/patients" -H "Authorization: Bearer $TOKEN_B")
COUNT_B=$(echo "$PATIENTS_B" | jq 'length')
[ "$COUNT_B" -eq 0 ] && pass "Caregiver B sees 0 patients (not linked)" || fail "Caregiver B should see 0 patients, got $COUNT_B"

# ── Link Caregiver B to Patient ───────────────────────────────────────────────
section "Patients — link caregiver (many-to-many)"
LINK_STATUS=$(curl -s -o /dev/null -w "%{http_code}" \
  -X POST "$BASE/patients/$PATIENT_ID/caregivers" \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $TOKEN_A" \
  -d "{\"caregiver_id\":\"$CG_B_ID\"}")
[ "$LINK_STATUS" = "204" ] && pass "Caregiver B linked to patient (HTTP 204)" || fail "Link failed, got $LINK_STATUS"

# Caregiver B should now see the patient
PATIENTS_B2=$(curl -sf "$BASE/patients" -H "Authorization: Bearer $TOKEN_B")
COUNT_B2=$(echo "$PATIENTS_B2" | jq 'length')
[ "$COUNT_B2" -ge 1 ] && pass "Caregiver B now sees $COUNT_B2 patient(s) after linking" || fail "Caregiver B should see patient after linking"

# ── Log Symptoms ──────────────────────────────────────────────────────────────
section "Symptoms — create"
LOG=$(curl -sf -X POST "$BASE/symptoms" \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $TOKEN_A" \
  -d "{\"patient_id\":\"$PATIENT_ID\",\"symptom\":\"fatigue\",\"severity\":6,\"notes\":\"After PE class\"}")
LOG_ID=$(echo "$LOG" | jq -r '.id')
[ -n "$LOG_ID" ] && pass "Created symptom log (id=$LOG_ID)" || fail "Symptom log creation failed"

# Caregiver B (also linked) can also log
LOG_B=$(curl -sf -X POST "$BASE/symptoms" \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $TOKEN_B" \
  -d "{\"patient_id\":\"$PATIENT_ID\",\"symptom\":\"muscle soreness\",\"severity\":4}")
LOG_B_ID=$(echo "$LOG_B" | jq -r '.id')
[ -n "$LOG_B_ID" ] && pass "Caregiver B can also log symptoms (many-to-many)" || fail "Caregiver B symptom log failed"

# Invalid severity
INVALID=$(curl -s -o /dev/null -w "%{http_code}" -X POST "$BASE/symptoms" \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $TOKEN_A" \
  -d "{\"patient_id\":\"$PATIENT_ID\",\"symptom\":\"x\",\"severity\":11}")
[ "$INVALID" = "400" ] && pass "Severity 11 rejected (HTTP 400)" || fail "Expected 400 for severity 11, got $INVALID"

# ── List Symptoms ─────────────────────────────────────────────────────────────
section "Symptoms — list"
LOGS=$(curl -sf "$BASE/symptoms" -H "Authorization: Bearer $TOKEN_A")
LOGS_COUNT=$(echo "$LOGS" | jq 'length')
[ "$LOGS_COUNT" -ge 1 ] && pass "GET /symptoms → $LOGS_COUNT log(s) for caregiver A" || fail "Expected at least 1 log"

PATIENT_LOGS=$(curl -sf "$BASE/patients/$PATIENT_ID/symptoms" -H "Authorization: Bearer $TOKEN_A")
PATIENT_LOGS_COUNT=$(echo "$PATIENT_LOGS" | jq 'length')
[ "$PATIENT_LOGS_COUNT" -ge 2 ] && pass "GET /patients/:id/symptoms → $PATIENT_LOGS_COUNT log(s) (both caregivers)" || fail "Expected at least 2 logs for patient"

# ── Summary ───────────────────────────────────────────────────────────────────
echo
echo "${BOLD}All checks passed.${RESET}"
