FUNCTION hrd(d INTEGER)
    RETURNS VARCHAR
    BEGIN
        DECLARE answer VARCHAR DEFAULT 'About ';
        DECLARE years REAL;
        DECLARE months REAL;
        SET years = truncate(d / 365);
        IF years > 0 THEN
            SET answer = answer || format('%1.0f', years) || ' year';
        END IF;
        IF years > 1 THEN
            SET answer = answer || 's';
        END IF;
        SET d = d - cast(years AS INTEGER) * 365;
        SET months = truncate(d / 30);
        IF months > 0 AND years > 0 THEN
            SET answer = answer || ' and ';
        END IF;
        IF months > 0 THEN
            SET answer = answer || format('%1.0f', months) || ' month';
        END IF;
        IF months > 1 THEN
            SET answer = answer || 's';
        END IF;
        IF years < 1 AND months < 1 THEN
            SET answer = 'Less than 1 month';
        END IF;
        RETURN answer;
    END;

CREATE FUNCTION labels()
    RETURNS BIGINT
    NOT DETERMINISTIC
    COMMENT 'x'
    BEGIN
        DECLARE a, b INTEGER DEFAULT 0;
        top: WHILE a < 10 DO
            SET a = a + 1;
            IF a < 3 THEN
                ITERATE top;
            END IF;

            -- next
            CASE a
                WHEN 1 THEN
                    RETURN 1;
                WHEN 2 THEN
                    SET b = 1;
                    SET a = 2;
                ELSE
                    RETURN 3;
            END CASE;
        END WHILE;
        r: REPEAT
            SET a = 1;
        UNTIL a >= 10
        END REPEAT;
        l: LOOP
            LEAVE l;
        END LOOP;
        RETURN b;
    END;
