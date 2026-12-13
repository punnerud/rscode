/* snprintf for the C code linked into the page (Oniguruma's error texts): %s %c %d %u %x %% with an optional
   zero flag and width. Rust cannot define a C variadic function on stable, so this one file is C. */
#include <stdarg.h>
#include <stddef.h>

static void put(char *buffer, size_t size, size_t *length, char c) {
	if (*length + 1 < size) buffer[*length] = c;
	(*length)++;
}

int vsnprintf(char *buffer, size_t size, const char *format, va_list arguments) {
	size_t length = 0;
	for (; *format; format++) {
		if (*format != '%') { put(buffer, size, &length, *format); continue; }
		format++;
		char pad = ' ';
		int width = 0;
		if (*format == '0') { pad = '0'; format++; }
		while (*format >= '0' && *format <= '9') width = width * 10 + (*format++ - '0');
		while (*format == 'l' || *format == 'z' || *format == 'h') format++;
		if (*format == 's') {
			const char *text = va_arg(arguments, const char *);
			if (!text) text = "(null)";
			while (*text) put(buffer, size, &length, *text++);
		} else if (*format == 'c') {
			put(buffer, size, &length, (char)va_arg(arguments, int));
		} else if (*format == 'd' || *format == 'u' || *format == 'x' || *format == 'X') {
			unsigned base = (*format == 'x' || *format == 'X') ? 16 : 10;
			const char *digits = *format == 'X' ? "0123456789ABCDEF" : "0123456789abcdef";
			unsigned value;
			int negative = 0;
			if (*format == 'd') { int number = va_arg(arguments, int); negative = number < 0; value = negative ? 0u - (unsigned)number : (unsigned)number; }
			else value = va_arg(arguments, unsigned);
			char reversed[12];
			int count = 0;
			do { reversed[count++] = digits[value % base]; value /= base; } while (value);
			if (negative) put(buffer, size, &length, '-');
			for (int padding = width - count - negative; padding > 0; padding--) put(buffer, size, &length, pad);
			while (count) put(buffer, size, &length, reversed[--count]);
		} else if (*format == '%') {
			put(buffer, size, &length, '%');
		} else if (!*format) {
			break;
		}
	}
	if (size) buffer[length < size ? length : size - 1] = 0;
	return (int)length;
}

int snprintf(char *buffer, size_t size, const char *format, ...) {
	va_list arguments;
	va_start(arguments, format);
	int length = vsnprintf(buffer, size, format, arguments);
	va_end(arguments);
	return length;
}
