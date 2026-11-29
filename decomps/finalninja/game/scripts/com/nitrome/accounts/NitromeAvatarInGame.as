package com.nitrome.accounts
{
   import flash.display.DisplayObject;
   import flash.display.MovieClip;
   import flash.events.Event;
   import flash.events.MouseEvent;
   
   public class NitromeAvatarInGame extends MovieClip
   {
      
      public static const SIZE_64:int = 64;
      
      public static const SIZE_32:int = 32;
      
      public static const SIZE_16:int = 16;
      
      public static const SIZE_5:int = 5;
      
      public var display:MovieClip;
      
      protected var delayCount:int = 0;
      
      protected var _player:DisplayObject;
      
      public var index:int = -1;
      
      protected var _avatarClass:NitromeAvatarManager;
      
      protected var h:Number = 0;
      
      public var isListening:Boolean;
      
      protected var w:Number = 0;
      
      public var hasDetected:Boolean;
      
      public function NitromeAvatarInGame()
      {
         super();
         stop();
      }
      
      private function onRemove(param1:Event) : void
      {
         removeEventListener(Event.REMOVED_FROM_STAGE,this.onRemove);
         removeEventListener(MouseEvent.CLICK,this.onClick);
      }
      
      public function avatarSetUp(param1:Boolean = true, param2:int = 16, param3:int = -1) : void
      {
         this.index = param3;
         if(Ticker.instance)
         {
            this.addAvatardisplay(param2);
            this._avatarClass = NitromeAvatarManager.getInstance();
            this._avatarClass.init(this);
            if(this.index >= NitromeAvatarManager.hash.length || this.index >= NitromeAvatarManager.avatar_id.length)
            {
               throw Error("Whoops!:- Number of Avatars expected does not match the hash and ids in the NitromeAvatarManager Class");
            }
            if(param3 == -1)
            {
               throw Error("Whoops!:- the avatarArrayIndex == -1. It hasn\'t been set properly");
            }
            if(param1)
            {
               mouseEnabled = true;
               addEventListener(MouseEvent.CLICK,this.onClick);
               addEventListener(Event.REMOVED_FROM_STAGE,this.onRemove);
            }
            else
            {
               mouseEnabled = false;
               addEventListener(Event.ENTER_FRAME,this.detectLoop);
               this.isListening = true;
            }
         }
         else
         {
            visible = false;
         }
      }
      
      public function cleanUp() : void
      {
         if(this.isListening)
         {
            this.isListening = false;
            removeEventListener(Event.ENTER_FRAME,this.detectLoop);
         }
      }
      
      public function passPlayer(param1:DisplayObject) : void
      {
         this._player = param1;
      }
      
      protected function rectDetect(param1:DisplayObject) : Boolean
      {
         if(param1.x < x)
         {
            return false;
         }
         if(param1.x > x + width)
         {
            return false;
         }
         if(param1.y < y)
         {
            return false;
         }
         if(param1.y > y + height)
         {
            return false;
         }
         return true;
      }
      
      protected function onClick(param1:MouseEvent) : void
      {
         this._avatarClass.avatarClicked(this.index);
      }
      
      protected function addAvatardisplay(param1:int) : void
      {
         if(param1 == SIZE_5)
         {
            this.display = new Avatar5();
         }
         else if(param1 == SIZE_16)
         {
            this.display = new Avatar16();
         }
         else if(param1 == SIZE_32)
         {
            this.display = new Avatar32();
         }
         else
         {
            this.display = new Avatar64();
         }
         addChild(this.display);
         this.display.stop();
         this.w = this.display.width;
         this.h = this.display.height;
      }
      
      protected function detectLoop(param1:Event) : void
      {
         if(!this.isListening)
         {
            return;
         }
         if(!this.hasDetected)
         {
            if(this._player)
            {
               if(this.rectDetect(this._player))
               {
                  this.hasDetected = true;
                  this.delayCount = 200;
                  Ticker.instance.tryToCollectAvatar(this.index);
               }
            }
         }
         else
         {
            --this.delayCount;
            if(this.delayCount <= 0)
            {
               this.delayCount = 0;
               this.hasDetected = false;
            }
            if(NitromeAvatarManager.avatars[this.index].alreadyCollected == true)
            {
               this.cleanUp();
               this.isListening = false;
               this.hasDetected = false;
            }
         }
      }
   }
}

