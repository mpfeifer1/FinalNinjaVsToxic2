package com.nitrome.accounts
{
   import flash.display.MovieClip;
   import flash.display.StageDisplayState;
   import flash.events.Event;
   import flash.events.MouseEvent;
   import flash.external.ExternalInterface;
   import flash.geom.Point;
   import flash.net.URLLoader;
   import flash.net.URLRequest;
   import flash.net.URLRequestMethod;
   import flash.net.URLVariables;
   import flash.text.TextField;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol49")]
   public class Ticker extends MovieClip
   {
      
      public static const URL_CHECK_LOGIN:String = "http://www.nitrome.com/ajax/v1/check_login.php";
      
      public static const URL_IS_AVATAR_UNLOCKED:String = "http://www.nitrome.com/ajax/v1/is_avatar_unlocked.php";
      
      public static const URL_UNLOCK_AVATAR:String = "http://www.nitrome.com/ajax/v1/unlock_avatar.php";
      
      public static const URL_AVAILABLE_AVATAR:String = "http://www.nitrome.com/ajax/v1/is_avatar_available.php";
      
      public static const INTENT_AVATAR:String = "avatar";
      
      public static const INTENT_BADGE:String = "badge";
      
      public static var userLoggedIn:Boolean = true;
      
      public static var userName:String = "";
      
      public static var instance:Ticker = null;
      
      private const TF_SMALL_WIDTH:int = 160;
      
      private var _loc:Point = new Point();
      
      public const ICON_POS_LARGE:Point = new Point(180,-45);
      
      private var _inFrame:Boolean;
      
      private const TICKER_LARGE:int = 2;
      
      private const TF_SMALL_X:int = -100;
      
      private const TF_LARGE_WIDTH:int = 400;
      
      private var _alertComplete:Boolean;
      
      private var _nextMessages:Array;
      
      private const TF_MED_WIDTH:int = 280;
      
      private var _tickerSize:int = 0;
      
      private var _curMessage:String = "";
      
      private var checkAvatarIndex:int;
      
      public const ICON_POS_SMALL:Point = new Point(60,-45);
      
      private var _icon:TickerIcon;
      
      public const ICON_POS_MED:Point = new Point(120,-45);
      
      private var _readTime:int = 0;
      
      private const TF_LARGE_X:int = -220;
      
      private var _h:Number = 0;
      
      private const TICKER_SMALL:int = 0;
      
      public var txt:TextField;
      
      private var _w:Number = 0;
      
      private const TICKER_MED:int = 1;
      
      private const TF_MED_X:int = -160;
      
      public function Ticker()
      {
         super();
         if(instance)
         {
            return;
         }
         if(NitromeGame.isAtURL(NitromeGame.NITROME_URL))
         {
            trace(this,"fine");
            instance = this;
            this._w = width;
            this._h = height;
            this._loc.x = Math.floor(x);
            this._loc.y = Math.floor(y);
            this._inFrame = false;
            this._alertComplete = false;
            this._nextMessages = [];
            addEventListener(Event.ADDED_TO_STAGE,this.onAdded);
            return;
         }
         trace(this,"not at url");
         visible = false;
      }
      
      private function logInCheckResult(param1:Event) : void
      {
         var _loc2_:Object = this.buildResultObject(param1.target.data);
         if(_loc2_.status == 1)
         {
            userLoggedIn = true;
            userName = _loc2_.username;
         }
         else
         {
            userLoggedIn = false;
            userName = "Guest";
         }
         dispatchEvent(new Event("login_check_complete"));
      }
      
      private function setReadTime(param1:String) : Number
      {
         return 60 + param1.length * 2;
      }
      
      public function checkIfAvatarAlreadyCollectedOnDetection(param1:int = 0) : void
      {
         NitromeAvatarManager.activeAvatarIndex = param1;
         var _loc2_:URLRequest = new URLRequest();
         _loc2_.url = URL_IS_AVATAR_UNLOCKED;
         _loc2_.method = URLRequestMethod.POST;
         var _loc3_:URLVariables = new URLVariables();
         _loc3_.hash = NitromeAvatarManager.hash[param1];
         _loc3_.avatarid = NitromeAvatarManager.avatar_id[param1];
         _loc2_.data = _loc3_;
         var _loc4_:URLLoader = new URLLoader();
         _loc4_.load(_loc2_);
         _loc4_.addEventListener(Event.COMPLETE,this.alreadyCollectedResultOnDetection,false,0,true);
         trace("check collected");
      }
      
      private function onClick(param1:MouseEvent) : void
      {
         if(this._inFrame)
         {
            this._readTime = 0;
         }
      }
      
      private function calculateHoldingTimeWhenVisible() : void
      {
         this._readTime = this.setReadTime(this._curMessage);
      }
      
      protected function newAvatarResult(param1:Event) : void
      {
         var _loc2_:Object = this.buildResultObject(param1.target.data);
         var _loc3_:String = "";
         if(_loc2_.status == 1)
         {
            NitromeAvatarManager.avatars[NitromeAvatarManager.activeAvatarIndex].state = NitromeAvatarManager.COLLECTING;
            NitromeAvatarManager.avatars[NitromeAvatarManager.activeAvatarIndex].alreadyCollected = true;
            this.addIcon(_loc2_.icon,true);
         }
         else
         {
            NitromeAvatarManager.avatars[NitromeAvatarManager.activeAvatarIndex].alreadyCollected = false;
            NitromeAvatarManager.avatars[NitromeAvatarManager.activeAvatarIndex].state = NitromeAvatarManager.SHAKE;
            this.addIcon(_loc2_.icon);
         }
         _loc3_ = _loc2_.message;
         this.alert(_loc3_);
      }
      
      public function updateProfileWithAvatar(param1:int = 0) : void
      {
         var _loc2_:URLVariables = new URLVariables();
         _loc2_.hash = NitromeAvatarManager.hash[param1];
         _loc2_.avatarid = NitromeAvatarManager.avatar_id[param1];
         var _loc3_:URLRequest = new URLRequest();
         _loc3_.url = URL_UNLOCK_AVATAR;
         _loc3_.method = URLRequestMethod.POST;
         _loc3_.data = _loc2_;
         var _loc4_:URLLoader = new URLLoader();
         _loc4_.load(_loc3_);
         _loc4_.addEventListener(Event.COMPLETE,this.newAvatarResult);
      }
      
      private function finishAlert() : void
      {
         removeEventListener(Event.ENTER_FRAME,this.update);
         removeEventListener(MouseEvent.CLICK,this.onClick);
         this._alertComplete = false;
         this._readTime = 0;
         this._inFrame = false;
         this._curMessage = "";
         this.removeIcon();
         if(this._nextMessages.length > 0)
         {
            this.cueMessage();
            this.startAlert();
         }
      }
      
      private function startAlert() : void
      {
         NitromeGame.sound_manager.playSound("ticker_alert");
         this.txt.text = this._curMessage;
         this._inFrame = false;
         this._alertComplete = false;
         addEventListener(Event.ENTER_FRAME,this.update);
         addEventListener(MouseEvent.CLICK,this.onClick);
      }
      
      private function moveIntoFrame() : Boolean
      {
         var _loc1_:Number = y;
         y = Math.ceil(_loc1_ * 0.8 + this._h * 0.2);
         if(y >= this._h)
         {
            y = this._h;
            return true;
         }
         return false;
      }
      
      protected function buildResultObject(param1:String) : Object
      {
         var _loc4_:String = null;
         var _loc5_:String = null;
         var _loc7_:Array = null;
         var _loc2_:Array = [];
         var _loc3_:Object = new Object();
         _loc2_ = param1.split("|");
         var _loc6_:int = 0;
         while(_loc6_ < _loc2_.length)
         {
            _loc7_ = _loc2_[_loc6_].split(":");
            _loc4_ = _loc7_[0];
            _loc5_ = _loc4_ != "icon" ? _loc7_[1] : decodeURIComponent(_loc7_[1]);
            _loc3_[_loc4_] = _loc5_;
            _loc6_++;
         }
         return _loc3_;
      }
      
      private function formatTickerDisplay() : void
      {
         switch(this._tickerSize)
         {
            case this.TICKER_SMALL:
               gotoAndStop("small");
               this.txt.x = this.TF_SMALL_X;
               this.txt.width = this.TF_SMALL_WIDTH;
               break;
            case this.TICKER_MED:
               gotoAndStop("medium");
               this.txt.x = this.TF_MED_X;
               this.txt.width = this.TF_MED_WIDTH;
               break;
            case this.TICKER_LARGE:
               gotoAndStop("large");
               this.txt.x = this.TF_LARGE_X;
               this.txt.width = this.TF_LARGE_WIDTH;
         }
      }
      
      private function removeIcon() : void
      {
         if(this._icon)
         {
            removeChild(this._icon);
            this._icon = null;
         }
      }
      
      private function logInCheckResultWithAlert(param1:Event) : void
      {
         var _loc2_:Object = this.buildResultObject(param1.target.data);
         var _loc3_:String = "";
         if(_loc2_.status == 1)
         {
            userLoggedIn = true;
            userName = _loc2_.username;
         }
         else
         {
            userLoggedIn = false;
            userName = "Guest";
         }
         if(_loc2_.message)
         {
            if(userName != "Guest")
            {
               _loc3_ = userName + " " + _loc2_.message;
            }
            else
            {
               _loc3_ = _loc2_.message;
            }
            this.alert(_loc3_);
            this.addIcon(_loc2_.icon);
         }
         dispatchEvent(new Event("login_check_complete"));
      }
      
      private function setTickerSize() : void
      {
         if(this._curMessage.length <= 45)
         {
            this._tickerSize = this.TICKER_SMALL;
         }
         else if(this._curMessage.length <= 85)
         {
            this._tickerSize = this.TICKER_MED;
         }
         else
         {
            this._tickerSize = this.TICKER_LARGE;
         }
         this.formatTickerDisplay();
      }
      
      public function tryToCollectAvatar(param1:int) : void
      {
         trace("try to collect");
         this.checkIfAvatarAlreadyCollectedOnDetection(param1);
      }
      
      public function hasAvatarAlreadyBeenCollected(param1:int = 0) : void
      {
         NitromeAvatarManager.activeAvatarIndex = param1;
         var _loc2_:URLRequest = new URLRequest();
         _loc2_.url = URL_IS_AVATAR_UNLOCKED;
         _loc2_.method = URLRequestMethod.POST;
         var _loc3_:URLVariables = new URLVariables();
         _loc3_.hash = NitromeAvatarManager.hash[param1];
         _loc3_.avatarid = NitromeAvatarManager.avatar_id[param1];
         _loc2_.data = _loc3_;
         var _loc4_:URLLoader = new URLLoader();
         _loc4_.load(_loc2_);
         _loc4_.addEventListener(Event.COMPLETE,this.alreadyCollectedResult,false,0,true);
      }
      
      protected function alreadyCollectedResultOnDetection(param1:Event) : void
      {
         var _loc3_:String = null;
         var _loc2_:Object = this.buildResultObject(param1.target.data);
         if(_loc2_.status == 1)
         {
            NitromeAvatarManager.avatars[NitromeAvatarManager.activeAvatarIndex].alreadyCollected = true;
         }
         else
         {
            NitromeAvatarManager.avatars[NitromeAvatarManager.activeAvatarIndex].alreadyCollected = false;
            if(_loc2_.message)
            {
               _loc3_ = _loc2_.message;
               this.alert(_loc2_.message);
               this.addIcon(_loc2_.icon);
               NitromeAvatarManager.cannotCollect();
               trace("cannot collect");
            }
            else
            {
               NitromeAvatarManager.detected();
               trace("unlock avatar");
            }
         }
      }
      
      private function addIcon(param1:String, param2:Boolean = false) : void
      {
         this._icon = new TickerIcon(param1);
         if(this._tickerSize == this.TICKER_SMALL)
         {
            this._icon.x = this.ICON_POS_SMALL.x;
         }
         else if(this._tickerSize == this.TICKER_MED)
         {
            this._icon.x = this.ICON_POS_MED.x;
         }
         else
         {
            this._icon.x = this.ICON_POS_LARGE.x;
         }
         this._icon.y = this.ICON_POS_SMALL.y;
         addChild(this._icon);
         this._icon.isPresent = param2;
      }
      
      private function availableAvatarCheck(param1:Event = null) : void
      {
         var _loc2_:Object = null;
         var _loc3_:URLRequest = null;
         var _loc4_:URLVariables = null;
         var _loc5_:URLLoader = null;
         if(param1)
         {
            _loc2_ = this.buildResultObject(param1.target.data);
            if(_loc2_.status == 1)
            {
               NitromeAvatarManager.avatar_available[this.checkAvatarIndex] = true;
            }
            else
            {
               NitromeAvatarManager.avatar_available[this.checkAvatarIndex] = false;
            }
            ++this.checkAvatarIndex;
         }
         if(this.checkAvatarIndex < NitromeAvatarManager.avatar_available.length)
         {
            _loc3_ = new URLRequest();
            _loc3_.url = URL_AVAILABLE_AVATAR;
            _loc3_.method = URLRequestMethod.POST;
            _loc4_ = new URLVariables();
            _loc4_.hash = NitromeAvatarManager.hash[this.checkAvatarIndex];
            _loc4_.avatarid = NitromeAvatarManager.avatar_id[this.checkAvatarIndex];
            _loc3_.data = _loc4_;
            _loc5_ = new URLLoader();
            _loc5_.load(_loc3_);
            _loc5_.addEventListener(Event.COMPLETE,this.availableAvatarCheck,false,0,true);
         }
      }
      
      private function update(param1:Event) : void
      {
         var _loc2_:Number = NaN;
         var _loc3_:Number = NaN;
         if(!this._inFrame)
         {
            if(this.moveIntoFrame())
            {
               this._inFrame = true;
            }
            return;
         }
         if(this._readTime > 0)
         {
            --this._readTime;
            return;
         }
         if(!this._alertComplete)
         {
            if(stage.displayState == StageDisplayState.NORMAL)
            {
               if(Boolean(this._icon) && this._icon.isPresent)
               {
                  _loc2_ = x + this._icon.x;
                  _loc3_ = y + this._icon.y;
                  ExternalInterface.call("top.takeAvatarIcon",String(_loc2_),String(_loc3_));
                  this.removeIcon();
               }
            }
            this.moveOutOfFrame();
         }
         else
         {
            this.finishAlert();
         }
      }
      
      private function cueMessage(param1:String = null) : void
      {
         if(this._curMessage != "")
         {
            if(this._curMessage != param1)
            {
               this._nextMessages.push(param1);
            }
            else
            {
               trace("Nitrome Alert :: Message has been sent twice!");
            }
         }
         else if(param1)
         {
            this._curMessage = param1;
         }
         else
         {
            this._curMessage = this._nextMessages.shift();
         }
      }
      
      protected function alreadyCollectedResult(param1:Event) : void
      {
         var _loc3_:String = null;
         var _loc2_:Object = this.buildResultObject(param1.target.data);
         if(_loc2_.status == 1)
         {
            NitromeAvatarManager.avatars[NitromeAvatarManager.activeAvatarIndex].alreadyCollected = true;
         }
         else
         {
            NitromeAvatarManager.avatars[NitromeAvatarManager.activeAvatarIndex].alreadyCollected = false;
            if(_loc2_.message)
            {
               _loc3_ = _loc2_.message;
               this.alert(_loc2_.message);
            }
         }
      }
      
      private function moveOutOfFrame() : void
      {
         var _loc1_:Number = y;
         y = Math.floor(_loc1_ = _loc1_ * 0.92);
         if(y == this._loc.y)
         {
            this._alertComplete = true;
         }
      }
      
      public function alert(param1:String) : void
      {
         var _loc2_:int = parent.numChildren - 1;
         parent.setChildIndex(this,_loc2_);
         if(!param1 || param1.length <= 3 || MovieClip(root).currentFrameLabel == "title_screen")
         {
            return;
         }
         this.cueMessage(param1);
         this.calculateHoldingTimeWhenVisible();
         this.setTickerSize();
         this.startAlert();
      }
      
      private function onAdded(param1:Event) : void
      {
         removeEventListener(Event.ADDED_TO_STAGE,this.onAdded);
         this.checkLogIn();
         this.initAvailableAvatars();
      }
      
      public function checkLogIn(param1:Boolean = true, param2:String = "") : void
      {
         var _loc5_:URLVariables = null;
         var _loc3_:URLRequest = new URLRequest();
         _loc3_.url = URL_CHECK_LOGIN;
         _loc3_.method = URLRequestMethod.POST;
         if(param2 != "")
         {
            _loc5_ = new URLVariables();
            _loc5_.intent = param2;
            _loc3_.data = _loc5_;
         }
         var _loc4_:URLLoader = new URLLoader();
         _loc4_.load(_loc3_);
         if(param1)
         {
            _loc4_.addEventListener(Event.COMPLETE,this.logInCheckResultWithAlert,false,0,true);
         }
         else
         {
            _loc4_.addEventListener(Event.COMPLETE,this.logInCheckResult,false,0,true);
         }
      }
      
      protected function initAvailableAvatars() : void
      {
         var _loc1_:int = 0;
         NitromeAvatarManager.avatar_available = new Array(NitromeAvatarManager.avatar_id.length);
         _loc1_ = 0;
         while(_loc1_ < NitromeAvatarManager.avatar_available.length)
         {
            NitromeAvatarManager.avatar_available[_loc1_] = false;
            _loc1_++;
         }
         this.checkAvatarIndex = 0;
         this.availableAvatarCheck();
      }
   }
}

