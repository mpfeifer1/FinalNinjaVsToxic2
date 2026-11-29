package com.nitrome.accounts
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class NitromeAvatarManager extends MovieClip
   {
      
      public static var avatar_available:Array;
      
      public static var avatars:Array;
      
      public static var hash:Array = ["c5141ba9068499e5e99c6c9edea5174f","7ddc609ef4501d7a8172d2aea41bf705"];
      
      public static var avatar_id:Array = ["70","73"];
      
      public static var activeAvatarIndex:int = 0;
      
      public static var alreadyCollected:Boolean = false;
      
      public static var state:int = 0;
      
      public static const NORM:int = 0;
      
      public static const SHAKE:int = 1;
      
      public static const COLLECTING:int = 2;
      
      public static const ALREADY_COLLECTED:int = 3;
      
      private static var instance:NitromeAvatarManager = null;
      
      private static var canInstantiate:Boolean = false;
      
      private var anim:MovieClip;
      
      protected var _index:int = 0;
      
      public function NitromeAvatarManager()
      {
         super();
         if(!canInstantiate)
         {
            throw Error("Whoops!:- Use the getInstance method rather than new");
         }
      }
      
      public static function getInstance() : NitromeAvatarManager
      {
         if(NitromeAvatarManager.instance == null)
         {
            canInstantiate = true;
            NitromeAvatarManager.instance = new NitromeAvatarManager();
            canInstantiate = false;
         }
         return NitromeAvatarManager.instance;
      }
      
      public static function detected() : void
      {
         Ticker.instance.updateProfileWithAvatar(activeAvatarIndex);
      }
      
      public static function cannotCollect() : void
      {
         avatars[activeAvatarIndex].state = SHAKE;
      }
      
      public function init(param1:NitromeAvatarInGame) : void
      {
         var _loc2_:Object = new Object();
         if(param1)
         {
            _loc2_.mc = param1;
            _loc2_.alreadyCollected = false;
            _loc2_.state = NORM;
            if(!avatars)
            {
               avatars = new Array(hash.length);
               addEventListener(Event.ENTER_FRAME,this.step,false,0,true);
            }
            avatars[param1.index] = _loc2_;
            Ticker.instance.checkLogIn(false);
            this.setUpAvatar(param1.index);
            if(avatar_available[param1.index])
            {
               if(Ticker.userLoggedIn)
               {
                  Ticker.instance.hasAvatarAlreadyBeenCollected(param1.index);
               }
               else
               {
                  _loc2_.alreadyCollected = false;
               }
            }
            else
            {
               _loc2_.alreadyCollected = true;
            }
            return;
         }
         throw Error("Der!:- Need to pass an avatar into NitromeAvatarManager init()");
      }
      
      protected function displayManager() : void
      {
         var _loc2_:MovieClip = null;
         var _loc1_:int = 0;
         for(; _loc1_ < avatars.length; _loc1_++)
         {
            if(!avatars[_loc1_])
            {
               continue;
            }
            _loc2_ = NitromeAvatarInGame(avatars[_loc1_].mc).display;
            switch(avatars[_loc1_].state)
            {
               case NORM:
                  if(_loc2_.currentFrameLabel != "norm")
                  {
                     _loc2_.gotoAndStop("norm");
                  }
                  break;
               case SHAKE:
                  if(_loc2_.currentFrameLabel != "shake")
                  {
                     _loc2_.gotoAndStop("shake");
                  }
                  if(_loc2_.anim.currentFrame == _loc2_.anim.totalFrames)
                  {
                     avatars[_loc1_].state = NORM;
                  }
                  break;
               case COLLECTING:
                  if(_loc2_.currentFrameLabel != "collect")
                  {
                     _loc2_.gotoAndStop("collect");
                  }
                  if(_loc2_.anim.currentFrame == _loc2_.anim.totalFrames)
                  {
                     avatars[_loc1_].state = ALREADY_COLLECTED;
                     _loc2_.visible = false;
                  }
                  break;
               case ALREADY_COLLECTED:
                  _loc2_.visible = false;
                  _loc2_.gotoAndStop("norm");
            }
         }
      }
      
      protected function stateManager() : void
      {
         var _loc1_:int = 0;
         for(; _loc1_ < avatars.length; _loc1_++)
         {
            if(!avatars[_loc1_])
            {
               continue;
            }
            switch(avatars[_loc1_].state)
            {
               case ALREADY_COLLECTED:
                  if(!Ticker.userLoggedIn)
                  {
                     avatars[_loc1_].state = NORM;
                  }
                  break;
               case NORM:
                  if(avatars[_loc1_].alreadyCollected == true)
                  {
                     avatars[_loc1_].state = ALREADY_COLLECTED;
                  }
            }
         }
      }
      
      protected function step(param1:Event) : void
      {
         this.stateManager();
         this.displayManager();
      }
      
      protected function setUpAvatar(param1:int) : void
      {
         if(avatars[param1].alreadyCollected == true)
         {
            avatars[param1].state = ALREADY_COLLECTED;
         }
         else
         {
            avatars[param1].state = NORM;
         }
      }
      
      public function avatarClicked(param1:int) : void
      {
         Ticker.instance.tryToCollectAvatar(param1);
      }
   }
}

