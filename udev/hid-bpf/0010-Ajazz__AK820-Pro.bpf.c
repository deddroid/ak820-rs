// SPDX-License-Identifier: GPL-2.0 OR MIT
/* Copyright (c) 2026 Chellsea
 *
 * Ajazz AK820 Pro (0c45:8009, wired) F13-F24
 *
 * The keyboard's configuration software can remap any key to F13-F24, and
 * the firmware then sends Keyboard usages 0x68-0x73 in the boot keyboard
 * report on interface 0. That interface declares its key array with
 * Usage Maximum (0x65), so hid-input drops every usage above it and the
 * remapped keys never reach evdev.
 *
 * Raise Usage Maximum to 0xff. Logical Maximum is already 255, so the
 * array then covers every value the firmware can send and 0x68-0x73 map to
 * KEY_F13-KEY_F24. The report layout does not change.
 *
 * The 2.4G receiver (0c45:fefe) and the Bluetooth connection already
 * declare Usage Maximum (255) and are not affected. The vendor ID belongs to the Microdia/Sonix chip and is
 * shared with other keyboards, so the probe only accepts this exact
 * 65-byte descriptor.
 *
 * Interface 0, end of the descriptor, byte offsets on the right:
 *
 * 0x95, 0x06,        //  Report Count (6)                        46
 * 0x75, 0x08,        //  Report Size (8)                         48
 * 0x15, 0x00,        //  Logical Minimum (0)                     50
 * 0x26, 0xff, 0x00,  //  Logical Maximum (255)                   52
 * 0x05, 0x07,        //  Usage Page (Keyboard)                   55
 * 0x19, 0x00,        //  Usage Minimum (0)                       57
 * 0x2a, 0x65, 0x00,  //  Usage Maximum (101)                     59
 * 0x81, 0x00,        //  Input (Data,Arr,Abs)                    62
 * 0xc0,              // End Collection                           64
 */

#include "vmlinux.h"
#include "hid_bpf.h"
#include "hid_bpf_helpers.h"
#include <bpf/bpf_tracing.h>

#define VID_MICRODIA		0x0C45
#define PID_AK820_PRO		0x8009

#define RDESC_SIZE		65
#define KEYS_OFFSET		52

HID_BPF_CONFIG(
	HID_DEVICE(BUS_USB, HID_GROUP_GENERIC, VID_MICRODIA, PID_AK820_PRO)
);

static const __u8 key_array[] = {
	0x26, 0xff, 0x00,	// Logical Maximum (255)
	0x05, 0x07,		// Usage Page (Keyboard)
	0x19, 0x00,		// Usage Minimum (0)
	0x2a, 0x65, 0x00,	// Usage Maximum (101)
	0x81, 0x00,		// Input (Data,Arr,Abs)
	0xc0,			// End Collection
};

SEC(HID_BPF_RDESC_FIXUP)
int BPF_PROG(hid_rdesc_fixup_ajazz_ak820_pro, struct hid_bpf_ctx *hctx)
{
	__u8 *data = hid_bpf_get_data(hctx, 0, HID_MAX_DESCRIPTOR_SIZE);

	if (!data)
		return 0; /* EPERM check */

	if (__builtin_memcmp(data + KEYS_OFFSET, key_array, sizeof(key_array)))
		return 0;

	/* Usage Maximum (101) -> Usage Maximum (255) */
	data[KEYS_OFFSET + 8] = 0xff;

	return RDESC_SIZE;
}

HID_BPF_OPS(ajazz_ak820_pro) = {
	.hid_rdesc_fixup = (void *)hid_rdesc_fixup_ajazz_ak820_pro,
};

SEC("syscall")
int probe(struct hid_bpf_probe_args *ctx)
{
	/* interface 0 only: the 65-byte boot keyboard descriptor */
	ctx->retval = ctx->rdesc_size != RDESC_SIZE ||
		      __builtin_memcmp(ctx->rdesc + KEYS_OFFSET, key_array,
				       sizeof(key_array));
	if (ctx->retval)
		ctx->retval = -EINVAL;

	return 0;
}

char _license[] SEC("license") = "Dual MIT/GPL";
