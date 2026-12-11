



       //  < 🖨️ UTF-8 >

            // UTF-8 helpers operate on Unicode code points, without locale dependencies.
            // Invalid or truncated sequences return -1; valid sequences return 1..4 bytes.
            static inline int eh_utf8_decode_one(const char *text, size_t available, uint32_t *out_codepoint) {
                const unsigned char *s = (const unsigned char *)text;
                uint32_t cp;
                size_t need;
                size_t i;
                if (text == NULL || out_codepoint == NULL || available == 0U) { return -1; }
                if (s[0] <= 0x7FU) { *out_codepoint = s[0]; return 1; }
                if (s[0] >= 0xC2U && s[0] <= 0xDFU) { cp = s[0] & 0x1FU; need = 2U; }
                else if (s[0] >= 0xE0U && s[0] <= 0xEFU) { cp = s[0] & 0x0FU; need = 3U; }
                else if (s[0] >= 0xF0U && s[0] <= 0xF4U) { cp = s[0] & 0x07U; need = 4U; }
                else { return -1; }
                if (available < need) { return -1; }
                for (i = 1U; i < need; ++i) {
                    if ((s[i] & 0xC0U) != 0x80U) { return -1; }
                    cp = (cp << 6U) | (uint32_t)(s[i] & 0x3FU);
                }
                if ((need == 3U && cp < 0x800U) || (need == 4U && cp < 0x10000U) ||
                    (cp >= 0xD800U && cp <= 0xDFFFU) || cp > 0x10FFFFU) { return -1; }
                *out_codepoint = cp;
                return (int)need;
            }

            static inline int eh_utf8_validate(const char *text) {
                size_t length;
                size_t offset = 0U;
                if (text == NULL) { return 0; }
                length = strlen(text);
                while (offset < length) {
                    uint32_t cp;
                    int bytes = eh_utf8_decode_one(text + offset, length - offset, &cp);
                    if (bytes < 0) { return 0; }
                    offset += (size_t)bytes;
                }
                return 1;
            }

            static inline size_t eh_utf8_length(const char *text) {
                size_t length;
                size_t offset = 0U;
                size_t count = 0U;
                if (text == NULL) { return 0U; }
                length = strlen(text);
                while (offset < length) {
                    uint32_t cp;
                    int bytes = eh_utf8_decode_one(text + offset, length - offset, &cp);
                    if (bytes < 0) { return SIZE_MAX; }
                    offset += (size_t)bytes;
                    ++count;
                }
                return count;
            }

            static inline int eh_utf8_encode(uint32_t codepoint, char out[5]) {
                if (out == NULL || codepoint > 0x10FFFFU || (codepoint >= 0xD800U && codepoint <= 0xDFFFU)) { return -1; }
                if (codepoint <= 0x7FU) { out[0] = (char)codepoint; out[1] = '\0'; return 1; }
                if (codepoint <= 0x7FFU) {
                    out[0] = (char)(0xC0U | (codepoint >> 6U)); out[1] = (char)(0x80U | (codepoint & 0x3FU)); out[2] = '\0'; return 2;
                }
                if (codepoint <= 0xFFFFU) {
                    out[0] = (char)(0xE0U | (codepoint >> 12U)); out[1] = (char)(0x80U | ((codepoint >> 6U) & 0x3FU));
                    out[2] = (char)(0x80U | (codepoint & 0x3FU)); out[3] = '\0'; return 3;
                }
                out[0] = (char)(0xF0U | (codepoint >> 18U)); out[1] = (char)(0x80U | ((codepoint >> 12U) & 0x3FU));
                out[2] = (char)(0x80U | ((codepoint >> 6U) & 0x3FU)); out[3] = (char)(0x80U | (codepoint & 0x3FU)); out[4] = '\0'; return 4;
            }
        
        //  < 🖨️ UTF-8 />
