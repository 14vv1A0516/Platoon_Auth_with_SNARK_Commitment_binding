from mn_wifi.cli import CLI
from mn_wifi.net import Mininet_wifi
from mn_wifi.node import OVSKernelAP 
from mn_wifi.link import wmediumd
from mn_wifi.wmediumdConnector import interference
from mininet.log import setLogLevel, info
from mininet.node import RemoteController
from mininet.term import makeTerm 

def topology(): 
    net = Mininet_wifi(controller= RemoteController, accessPoint=OVSKernelAP, link=wmediumd, wmediumd_mode=interference)
    # net = Mininet_wifi(link=wmediumd, wmediumd_mode=interference)
    info("*** Creating AP\n")

    RSU1 = net.addAccessPoint('RSU1', ssid='RSU1-SSID', mode='g', channel='1', position='55,100,0', range=60)
    RSU2 = net.addAccessPoint('RSU2', ssid='RSU2-SSID', mode='g', channel='1', position='145,100,0', range=60)
    RSU3 = net.addAccessPoint('RSU3', ssid='RSU3-SSID', mode='g', channel='1', position='235,100,0', range=60)
    
    # RSU1 = net.addStation(f'RSU1', wlans=1, ip=f'10.0.0.100/8', position='75,100,0', range=70)
    info("*** Creating Stations\n")

    head = net.addStation('head', ip='10.0.0.50/8', mac='00:00:00:00:00:78', position='55,100,0', range=4)

    sta1 = net.addStation('sta1', ip='10.0.0.1/8', mac='00:00:00:00:00:01', position='65,100,0', range=4)
    sta2 = net.addStation('sta2', ip='10.0.0.2/8', mac='00:00:00:00:00:02', position='85,100,0', range=4)
    sta3 = net.addStation('sta3', ip='10.0.0.3/8', mac='00:00:00:00:00:03', position='65,100,0', range=4)
    sta4 = net.addStation('sta4', ip='10.0.0.4/8', mac='00:00:00:00:00:04', position='85,100,0', range=4)
    sta5 = net.addStation('sta5', ip='10.0.0.5/8', mac='00:00:00:00:00:05', position='65,100,0', range=4)
    
    sta6 = net.addStation('sta6', ip='10.0.0.6/8', mac='00:00:00:00:00:06', position='85,100,0', range=4)
    sta7 = net.addStation('sta7', ip='10.0.0.7/8', mac='00:00:00:00:00:07', position='65,100,0', range=4)
    sta8 = net.addStation('sta8', ip='10.0.0.8/8', mac='00:00:00:00:00:08', position='85,100,0', range=4)
    sta9 = net.addStation('sta9', ip='10.0.0.9/8', mac='00:00:00:00:00:09', position='65,100,0', range=4)
    sta10 = net.addStation('sta10', ip='10.0.0.10/8', mac='00:00:00:00:00:10', position='85,100,0', range=4)
    sta11 = net.addStation('sta11', ip='10.0.0.11/8', mac='00:00:00:00:00:11', position='65,100,0', range=4)
    
    sta12 = net.addStation('sta12', ip='10.0.0.12/8', mac='00:00:00:00:00:12', position='85,100,0', range=4)
    '''
    sta13 = net.addStation('sta13', ip='10.0.0.13/8', mac='00:00:00:00:00:13', position='65,100,0', range=4)
    sta14 = net.addStation('sta14', ip='10.0.0.14/8', mac='00:00:00:00:00:14', position='85,100,0', range=4)
    sta15 = net.addStation('sta15', ip='10.0.0.15/8', mac='00:00:00:00:00:15', position='65,100,0', range=4)
    sta16 = net.addStation('sta16', ip='10.0.0.16/8', mac='00:00:00:00:00:16', position='85,100,0', range=4)
    sta17 = net.addStation('sta17', ip='10.0.0.17/8', mac='00:00:00:00:00:17', position='65,100,0', range=4)
    
    sta18 = net.addStation('sta18', ip='10.0.0.18/8', mac='00:00:00:00:00:18', position='85,100,0', range=4)
    sta19 = net.addStation('sta19', ip='10.0.0.19/8', mac='00:00:00:00:00:19', position='65,100,0', range=4)
    sta20 = net.addStation('sta20', ip='10.0.0.20/8', mac='00:00:00:00:00:20', position='85,100,0', range=4)
    sta21 = net.addStation('sta21', ip='10.0.0.21/8', mac='00:00:00:00:00:21', position='65,100,0', range=4)
    sta22 = net.addStation('sta22', ip='10.0.0.22/8', mac='00:00:00:00:00:22', position='85,100,0', range=4)
    sta23 = net.addStation('sta23', ip='10.0.0.23/8', mac='00:00:00:00:00:23', position='65,100,0', range=4)
    
    sta24 = net.addStation('sta24', ip='10.0.0.24/8', mac='00:00:00:00:00:24', position='85,100,0', range=4)
    sta25 = net.addStation('sta25', ip='10.0.0.25/8', mac='00:00:00:00:00:25', position='65,100,0', range=4)
    sta26 = net.addStation('sta26', ip='10.0.0.26/8', mac='00:00:00:00:00:26', position='85,100,0', range=4)
    sta27 = net.addStation('sta27', ip='10.0.0.27/8', mac='00:00:00:00:00:27', position='65,100,0', range=4)
    sta28 = net.addStation('sta28', ip='10.0.0.28/8', mac='00:00:00:00:00:28', position='85,100,0', range=4)
    sta29 = net.addStation('sta29', ip='10.0.0.29/8', mac='00:00:00:00:00:29', position='65,100,0', range=4)
    
    sta30 = net.addStation('sta30', ip='10.0.0.30/8', mac='00:00:00:00:00:30', position='85,100,0', range=4)
    sta31 = net.addStation('sta31', ip='10.0.0.31/8', mac='00:00:00:00:00:31', position='65,100,0', range=4)
    sta32 = net.addStation('sta32', ip='10.0.0.32/8', mac='00:00:00:00:00:32', position='85,100,0', range=4)
    sta33 = net.addStation('sta33', ip='10.0.0.33/8', mac='00:00:00:00:00:33', position='65,100,0', range=4)
    sta34 = net.addStation('sta34', ip='10.0.0.34/8', mac='00:00:00:00:00:34', position='85,100,0', range=4)
    sta35 = net.addStation('sta35', ip='10.0.0.35/8', mac='00:00:00:00:00:35', position='85,100,0', range=4)
    
    sta36 = net.addStation('sta36', ip='10.0.0.36/8', mac='00:00:00:00:00:36', position='85,100,0', range=4)
    sta37 = net.addStation('sta37', ip='10.0.0.37/8', mac='00:00:00:00:00:37', position='65,100,0', range=4)
    sta38 = net.addStation('sta38', ip='10.0.0.38/8', mac='00:00:00:00:00:38', position='85,100,0', range=4)
    sta39 = net.addStation('sta39', ip='10.0.0.39/8', mac='00:00:00:00:00:39', position='65,100,0', range=4)
    sta40 = net.addStation('sta40', ip='10.0.0.40/8', mac='00:00:00:00:00:40', position='85,100,0', range=4)
    sta41 = net.addStation('sta41', ip='10.0.0.41/8', mac='00:00:00:00:00:41', position='65,100,0', range=4)
    
    sta42 = net.addStation('sta42', ip='10.0.0.42/8', mac='00:00:00:00:00:42', position='85,100,0', range=4)
    sta43 = net.addStation('sta43', ip='10.0.0.43/8', mac='00:00:00:00:00:43', position='65,100,0', range=4)
    sta44 = net.addStation('sta44', ip='10.0.0.44/8', mac='00:00:00:00:00:44', position='85,100,0', range=4)
    sta45 = net.addStation('sta45', ip='10.0.0.45/8', mac='00:00:00:00:00:45', position='85,100,0', range=4)
    sta46 = net.addStation('sta46', ip='10.0.0.46/8', mac='00:00:00:00:00:46', position='85,100,0', range=4)
    sta47 = net.addStation('sta47', ip='10.0.0.47/8', mac='00:00:00:00:00:47', position='65,100,0', range=4)
    sta48 = net.addStation('sta48', ip='10.0.0.48/8', mac='00:00:00:00:00:48', position='85,100,0', range=4)
    
    sta49 = net.addStation('sta49', ip='10.0.0.49/8', mac='00:00:00:00:00:49', position='65,100,0', range=4)
    sta50 = net.addStation('sta50', ip='10.0.0.51/8', mac='00:00:00:00:00:50', position='85,100,0', range=4)
    sta51 = net.addStation('sta51', ip='10.0.0.52/8', mac='00:00:00:00:00:51', position='65,100,0', range=4)
    sta52 = net.addStation('sta52', ip='10.0.0.53/8', mac='00:00:00:00:00:52', position='85,100,0', range=4)
    sta53 = net.addStation('sta53', ip='10.0.0.54/8', mac='00:00:00:00:00:53', position='65,100,0', range=4)
    
    sta54 = net.addStation('sta54', ip='10.0.0.55/8', mac='00:00:00:00:00:54', position='85,100,0', range=4)
    sta55 = net.addStation('sta55', ip='10.0.0.56/8', mac='00:00:00:00:00:55', position='85,100,0', range=4)
    sta56 = net.addStation('sta56', ip='10.0.0.57/8', mac='00:00:00:00:00:56', position='85,100,0', range=4)
    sta57 = net.addStation('sta57', ip='10.0.0.58/8', mac='00:00:00:00:00:57', position='65,100,0', range=4)
    sta58 = net.addStation('sta58', ip='10.0.0.59/8', mac='00:00:00:00:00:58', position='85,100,0', range=4)
    sta59 = net.addStation('sta59', ip='10.0.0.60/8', mac='00:00:00:00:00:59', position='65,100,0', range=4)
    
    sta60 = net.addStation('sta60', ip='10.0.0.61/8', mac='00:00:00:00:00:60', position='85,100,0', range=4)
    '''
    
    # c1 = net.addController('C1', controller=RemoteController, ip='127.0.0.1', port=6633)

    net.setPropagationModel(model="logDistance", exp=4.3)

    info("*** Configuring WiFi Nodes\n")
    net.configureWifiNodes()

    info("*** Plotting graph\n")
    net.plotGraph(max_x=200, max_y=200)

    net.startMobility (time=0, seed=1, model='logDistance', ac_method='ssf') 

    net.mobility (head, 'start', time=8, position="2,70,0") # 150,105,0 # 2.9 m/s
    net.mobility (head, 'stop', time=69, position="180,70,0") # 10,105,0    
    
    net.mobility (sta1, 'start', time=11, position="2,76,0") # 150,105,0
    net.mobility (sta1, 'stop', time=71, position="180,76,0") # 10,105,0
    
    net.mobility (sta2, 'start', time=11, position="2,82,0") # 150,105,0
    net.mobility (sta2, 'stop', time=71, position="180,82,0") # 10,105,0
    
    net.mobility (sta3, 'start', time=11, position="2,88,0") # 150,105,0
    net.mobility (sta3, 'stop', time=71, position="180,88,0") # 10,105,0
    
    net.mobility (sta4, 'start', time=11, position="2,94,0") # 150,105,0
    net.mobility (sta4, 'stop', time=71, position="180,94,0") # 10,105,0
    
    net.mobility (sta5, 'start', time=11, position="2,100,0") # 150,105,0
    net.mobility (sta5, 'stop', time=71, position="180,100,0") # 10,105,0
    
    net.mobility (sta6, 'start', time=11, position="2,106,0") # 150,105,0
    net.mobility (sta6, 'stop', time=71, position="180,106,0") # 10,105,0

    net.mobility (sta7, 'start', time=11, position="2,112,0") # 150,105,0
    net.mobility (sta7, 'stop', time=71, position="180,112,0") # 10,105,0
    
    net.mobility (sta8, 'start', time=11, position="2,118,0") # 150,105,0
    net.mobility (sta8, 'stop', time=71, position="180,118,0") # 10,105,0

    net.mobility (sta9, 'start', time=11, position="2,124,0") # 150,105,0
    net.mobility (sta9, 'stop', time=71, position="180,124,0") # 10,105,0
    
    net.mobility (sta10, 'start', time=11, position="2,130,0") # 150,105,0
    net.mobility (sta10, 'stop', time=71, position="180,130,0") # 10,105,0

    net.mobility (sta11, 'start', time=11, position="2,136,0") # 150,105,0
    net.mobility (sta11, 'stop', time=71, position="180,136,0") # 10,105,0
    
    net.mobility (sta12, 'start', time=11, position="2,142,0") # 150,105,0
    net.mobility (sta12, 'stop', time=71, position="180,142,0") # 10,105,0
    '''
    net.mobility (sta13, 'start', time=13, position="2,76,0") # 150,105,0
    net.mobility (sta13, 'stop', time=74, position="180,76,0") # 10,105,0
    
    net.mobility (sta14, 'start', time=13, position="2,82,0") # 150,105,0
    net.mobility (sta14, 'stop', time=74, position="180,82,0") # 10,105,0

    net.mobility (sta15, 'start', time=13, position="2,88,0") # 150,105,0
    net.mobility (sta15, 'stop', time=74, position="180,88,0") # 10,105,0
    
    net.mobility (sta16, 'start', time=13, position="2,94,0") # 150,105,0
    net.mobility (sta16, 'stop', time=74, position="180,94,0") # 10,105,0

    net.mobility (sta17, 'start', time=13, position="2,100,0") # 150,105,0
    net.mobility (sta17, 'stop', time=74, position="180,100,0") # 10,105,0
    
    net.mobility (sta18, 'start', time=13, position="2,106,0") # 150,105,0
    net.mobility (sta18, 'stop', time=74, position="180,106,0") # 10,105,0

    net.mobility (sta19, 'start', time=13, position="2,112,0") # 150,105,0
    net.mobility (sta19, 'stop', time=74, position="180,112,0") # 10,105,0
    
    net.mobility (sta20, 'start', time=13, position="2,118,0") # 150,105,0
    net.mobility (sta20, 'stop', time=74, position="180,118,0") # 10,105,0

    net.mobility (sta21, 'start', time=13, position="2,124,0") # 150,105,0
    net.mobility (sta21, 'stop', time=74, position="180,124,0") # 10,105,0
    
    net.mobility (sta22, 'start', time=13, position="2,130,0") # 150,105,0
    net.mobility (sta22, 'stop', time=74, position="180,130,0") # 10,105,0

    net.mobility (sta23, 'start', time=13, position="2,136,0") # 150,105,0
    net.mobility (sta23, 'stop', time=74, position="180,136,0") # 10,105,0
    
    net.mobility (sta24, 'start', time=13, position="2,142,0") # 150,105,0
    net.mobility (sta24, 'stop', time=74, position="180,142,0") # 10,105,0
    
    net.mobility (sta25, 'start', time=15, position="2,76,0") # 150,105,0
    net.mobility (sta25, 'stop', time=76, position="180,76,0") # 10,105,0
    
    net.mobility (sta26, 'start', time=15, position="2,82,0") # 150,105,0
    net.mobility (sta26, 'stop', time=76, position="180,82,0") # 10,105,0

    net.mobility (sta27, 'start', time=15, position="2,88,0") # 150,105,0
    net.mobility (sta27, 'stop', time=76, position="180,88,0") # 10,105,0
    
    net.mobility (sta28, 'start', time=15, position="2,94,0") # 150,105,0
    net.mobility (sta28, 'stop', time=76, position="180,94,0") # 10,105,0

    net.mobility (sta29, 'start', time=15, position="2,100,0") # 150,105,0
    net.mobility (sta29, 'stop', time=76, position="180,100,0") # 10,105,0
    
    net.mobility (sta30, 'start', time=15, position="2,106,0") # 150,105,0
    net.mobility (sta30, 'stop', time=76, position="180,106,0") # 10,105,0

    net.mobility (sta31, 'start', time=15, position="2,112,0") # 150,105,0
    net.mobility (sta31, 'stop', time=76, position="180,112,0") # 10,105,0
    
    net.mobility (sta32, 'start', time=15, position="2,118,0") # 150,105,0
    net.mobility (sta32, 'stop', time=76, position="180,118,0") # 10,105,0
    
    net.mobility (sta33, 'start', time=15, position="2,124,0") # 150,105,0
    net.mobility (sta33, 'stop', time=76, position="180,124,0") # 10,105,0
    
    net.mobility (sta34, 'start', time=15, position="2,130,0") # 150,105,0
    net.mobility (sta34, 'stop', time=76, position="180,130,0") # 10,105,0
    
    net.mobility (sta35, 'start', time=15, position="2,136,0") # 150,105,0
    net.mobility (sta35, 'stop', time=76, position="180,136,0") # 10,105,0
    
    net.mobility (sta36, 'start', time=15, position="2,142,0") # 150,105,0
    net.mobility (sta36, 'stop', time=76, position="180,142,0") # 10,105,0

    net.mobility (sta37, 'start', time=17, position="2,76,0") # 150,105,0
    net.mobility (sta37, 'stop', time=78, position="180,76,0") # 10,105,0
    
    net.mobility (sta38, 'start', time=17, position="2,82,0") # 150,105,0
    net.mobility (sta38, 'stop', time=78, position="180,82,0") # 10,105,0

    net.mobility (sta39, 'start', time=17, position="2,88,0") # 150,105,0
    net.mobility (sta39, 'stop', time=78, position="180,88,0") # 10,105,0
    
    net.mobility (sta40, 'start', time=17, position="2,94,0") # 150,105,0
    net.mobility (sta40, 'stop', time=78, position="180,94,0") # 10,105,0
    
    net.mobility (sta41, 'start', time=17, position="2,100,0") # 150,105,0
    net.mobility (sta41, 'stop', time=78, position="180,100,0") # 10,105,0
    
    net.mobility (sta42, 'start', time=17, position="2,106,0") # 150,105,0
    net.mobility (sta42, 'stop', time=78, position="180,106,0") # 10,105,0
    
    net.mobility (sta43, 'start', time=17, position="2,112,0") # 150,105,0
    net.mobility (sta43, 'stop', time=78, position="180,112,0") # 10,105,0
    
    net.mobility (sta44, 'start', time=17, position="2,118,0") # 150,105,0
    net.mobility (sta44, 'stop', time=78, position="180,118,0") # 10,105,0
    
    net.mobility (sta45, 'start', time=17, position="2,124,0") # 150,105,0
    net.mobility (sta45, 'stop', time=78, position="180,124,0") # 10,105,0
    
    net.mobility (sta46, 'start', time=17, position="2,130,0") # 150,105,0
    net.mobility (sta46, 'stop', time=78, position="180,130,0") # 10,105,0

    net.mobility (sta47, 'start', time=17, position="2,136,0") # 150,105,0
    net.mobility (sta47, 'stop', time=78, position="180,136,0") # 10,105,0
    
    net.mobility (sta48, 'start', time=17, position="2,142,0") # 150,105,0
    net.mobility (sta48, 'stop', time=78, position="180,142,0") # 10,105,0
    
    net.mobility (sta49, 'start', time=17, position="2,148,0") # 150,105,0
    net.mobility (sta49, 'stop', time=78, position="180,148,0") # 10,105,0
    
    net.mobility (sta50, 'start', time=19, position="2,76,0") # 150,105,0
    net.mobility (sta50, 'stop', time=81, position="180,76,0") # 10,105,0
    
    net.mobility (sta51, 'start', time=19, position="2,82,0") # 150,105,0
    net.mobility (sta51, 'stop', time=81, position="180,82,0") # 10,105,0

    net.mobility (sta52, 'start', time=19, position="2,88,0") # 150,105,0
    net.mobility (sta52, 'stop', time=81, position="180,88,0") # 10,105,0
    
    net.mobility (sta53, 'start', time=19, position="2,94,0") # 150,105,0
    net.mobility (sta53, 'stop', time=81, position="180,94,0") # 10,105,0
    
    
    net.mobility (sta54, 'start', time=19, position="2,100,0") # 150,105,0
    net.mobility (sta54, 'stop', time=81, position="180,100,0") # 10,105,0
    
    net.mobility (sta55, 'start', time=19, position="2,106,0") # 150,105,0
    net.mobility (sta55, 'stop', time=81, position="180,106,0") # 10,105,0
    
    net.mobility (sta56, 'start', time=19, position="2,112,0") # 150,105,0
    net.mobility (sta56, 'stop', time=81, position="180,112,0") # 10,105,0
    
    net.mobility (sta57, 'start', time=19, position="2,118,0") # 150,105,0
    net.mobility (sta57, 'stop', time=81, position="180,118,0") # 10,105,0
    
    net.mobility (sta58, 'start', time=19, position="2,124,0") # 150,105,0
    net.mobility (sta58, 'stop', time=81, position="180,124,0") # 10,105,0
    
    net.mobility (sta59, 'start', time=19, position="2,130,0") # 150,105,0
    net.mobility (sta59, 'stop', time=81, position="180,130,0") # 10,105,0
    
    net.mobility (sta60, 'start', time=19, position="2,136,0") # 150,105,0
    net.mobility (sta60, 'stop', time=81, position="180,136,0") # 10,105,0
    '''
    net.stopMobility (time=450) 

    info("*** Starting Network\n")
    net.build()

    RSU1.cmd('ifconfig RSU1-wlan1 10.0.0.100/8')
    #c1.start()
    #makeTerm (RSU1)
    # RSU1.cmd('/home/mani/PhD/rust_sample_codes/Final_SNARK_Mn_WiFi/RSU_forward/target/release/RSU_forward --rsu-id 1 --sdnc-ip 127.0.0.1 > RSU1.log 2>&1 &')
    RSU1.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/RSU_forward/target/release/RSU_forward --rsu-id 1 --sdnc-ip 127.0.0.1 > RSU1.log 2>&1 &') # 10.61.5.154
    veh_ap1_auth_check = {}
    veh_ap2_auth_check = {}

    flag = {}

    ip_ct = 0
    for sta in net.stations :
        print (sta)
        flag[sta] = 0
        
    while True:
        for sta in net.stations:
            if sta.wintfs[0].associatedTo is not None:
                apx = str(sta.wintfs[0].associatedTo.node)

                if flag[sta] == 0:
                    flag[sta] = 1
                    veh_ap1_auth_check[str(sta)] = 0

                if apx == 'RSU1' and veh_ap1_auth_check[str(sta)] == 0:

                    if str(sta) == 'head':
                        # sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Leader/target/release/Auth_platoon_Leader LUxEQeY 59 > head.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta1':
                        # sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member xXitcQn > sta1.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta2':
                        # sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member 2Jf4hf8 > sta2.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1
                    
                    elif str(sta) == 'sta3':
                        # sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member wu8k3ba > sta3.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta4':
                        # sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member RNrIAWP > sta4.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta5':
                        # sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member xv4mVTr > sta5.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta6':
                        # sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member 7U57NI5 > sta6.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta7':
                        # sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member T8yPxeM > sta7.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta8':
                        # sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member fdUCkaY > sta8.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta9':
                        # sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member tUT3A2q > sta9.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta10':
                        # sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member 115H2ZJ > sta10.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta11':
                        # sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member I2nL94j > sta11.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta12':
                        # sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member dVfzBXp > sta12.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1
                    
                    elif str(sta) == 'sta13':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member 6hAAZsQ > sta13.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta14':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member vO9bRRv > sta14.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta15':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member Zg4djFF > sta15.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta16':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member udfAsuY > sta16.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta17':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member d3srFLo > sta17.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta18':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member zt955Oz > sta18.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta19':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member aYuH9aE > sta19.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta20':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member iU35LX5 > sta20.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta21':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member 6rFvpXx > sta21.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta22':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member I6j0skH > sta22.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1
                    
                    elif str(sta) == 'sta23':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member n2wkfvz > sta23.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta24':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member AB8cZXq > sta24.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta25':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member 61CPpbD > sta25.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta26':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member snFmfke > sta26.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1
                    
                    elif str(sta) == 'sta27':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member zqpps7X > sta27.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta28':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member efpUi59 > sta28.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta29':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member DW2bFy8 > sta29.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta30':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member dZMmEYG > sta30.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta31':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member nBleBg6 > sta31.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta32':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member 93HrNab > sta32.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta33':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member o9yWjM1 > sta33.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta34':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member iB5yrq9 > sta34.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta35':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member hrFFD9m > sta35.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta36':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member NooxMAT > sta36.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1
                    
                    elif str(sta) == 'sta37':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member 4m2MXcf > sta37.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta38':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member cegrZ7S > sta38.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta39':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member l5j17Dq > sta39.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta40':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member Ous6uCf > sta40.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta41':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member 0ParJdV > sta41.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta42':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member IKtVAU5 > sta42.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta43':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member JDMPI9R > sta43.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta44':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member UbHGFkG > sta44.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta45':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member mjAGRB2 > sta45.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta46':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member NdCjVbp > sta46.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1
                    
                    elif str(sta) == 'sta47':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member bJSYp5n > sta47.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta48':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member QFHzJQt > sta48.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta49':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member l5j17Dq > sta49.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta50':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member Ous6uCf > sta50.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta51':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member 0ParJdV > sta51.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta52':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member IKtVAU5 > sta52.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta53':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member JDMPI9R > sta53.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta54':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member UbHGFkG > sta54.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta55':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member mjAGRB2 > sta55.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta56':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member NdCjVbp > sta56.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1
                    
                    elif str(sta) == 'sta57':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member bJSYp5n > sta57.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta58':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member QFHzJQt > sta58.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta59':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member l5j17Dq > sta59.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                    elif str(sta) == 'sta60':
                        sta.cmd('/home/mani/PhD/rust_sample_codes/Final_Platoon_Auth_Codes_Aug_10/Platoon_protocol_SNARK/Auth_platoon_Member/target/release/Auth_platoon_Member Ous6uCf > sta60.log 2>&1 &')
                        print ("-------- Proof done for --- ", str(sta))
                        veh_ap1_auth_check[str(sta)] = 1

                '''
                elif apx == 'RSU2' and veh_ap2_auth_check[str(sta)] == 0 : 
                    #print ("Into sta and ap2 ...")
                    #print ("RSU2 Auth  ",str(sta)," associated with AP 2) # ", str(sta.wintfs[0].associatedTo.node))     
                        
                    if str(sta) == 'sta1' : # and veh_ap2_auth_check[str(sta)] == 0:
                            
                        # x = makeTerm (sta, cmd = "bash -c 'python3 Veh_RSU2_Auth.py 'HGZGUGR' '1'  > auth2_sta1.txt ;'") # > auth2_sta1.txt
                        print ("RSU2 Auth  done for ",str(sta))
                        veh_ap2_auth_check[str(sta)] = 1
                        
                    elif str(sta) == 'sta2' : # and veh_ap2_auth_check[str(sta)] == 0:
                            
                        # x = makeTerm (sta, cmd = "bash -c 'python3 Veh_RSU2_Auth.py 'ND858UN' '2' > auth2_sta2.txt  ;'") # > auth2_sta2.txt
                        print ("-------- RSU2 Auth  done for --- ", str(sta))
                        veh_ap2_auth_check[str(sta)] = 1
                        
                    elif str(sta) == 'sta3' : # and veh_ap2_auth_check[str(sta)] == 0:
                            
                        # x = makeTerm (sta, cmd = "bash -c 'python3 Veh_RSU2_Auth.py 'EBTIXP8' '3'  > auth2_sta3.txt ;'") # > auth2_sta3.txt
                        print ("-------- RSU2 Auth  done for --- ", str(sta))
                        veh_ap2_auth_check[str(sta)] = 1
                '''

                    
    info("*** Running CLI\n")
    CLI(net)

    info("*** Stopping Network\n")
    net.stop()

if __name__ == '__main__':
    setLogLevel('info')
    topology()
